//! Nhận diện tự động bằng luật: đề xuất Thực thể từ văn bản OCR, dựa vào cấu
//! trúc cố định của phần lý lịch trong bản án, cáo trạng.
//!
//! Văn bản được tách thành token (chuỗi chữ/số liền nhau) kèm "dấu ngăn cách"
//! đứng trước mỗi token (dấu câu, dấu cách, xuống dòng). Nhãn được so trên dạng
//! chữ thường bỏ dấu, nên chịu được lỗi OCR về dấu ("Mẹ dẻ", "Thâm phán"). Tên
//! người nhận ra nhờ chữ viết hoa đầu và việc không có dấu câu xen giữa.

use std::ops::Range;

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::search::mention_from_spans;
use crate::{DocumentText, EntityType, Mention, WordSpan};

/// Một Lần nhắc được đề xuất che, kèm Loại thực thể dự đoán.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Suggestion {
    pub entity_type: EntityType,
    pub mention: Mention,
}

/// Đề xuất các Lần nhắc cần che, theo thứ tự đọc, không chồng lên nhau.
/// Văn bản phải ở dạng NFC (xem [`DocumentText::normalized`]).
pub fn suggest(text: &DocumentText) -> Vec<Suggestion> {
    let mut out = Vec::new();
    for page in 0..text.pages.len() {
        let toks = tokens(text, page);
        let mut found: Vec<(EntityType, Range<usize>)> = Vec::new();
        for i in 0..toks.len() {
            rules_at(&toks, i, &mut found);
        }
        for (entity_type, range) in resolve(found) {
            out.push(Suggestion { entity_type, mention: mention_from_spans(text, spans(&toks[range])) });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Token

struct Tok {
    word: usize,
    page: usize,
    chars: Range<usize>,
    text: String,
    /// Chữ thường, bỏ dấu, đ → d.
    folded: String,
    /// Dấu câu, dấu cách, xuống dòng (`\n`) đứng trước token.
    sep: String,
}

impl Tok {
    fn is_capitalized(&self) -> bool {
        self.text.chars().next().is_some_and(char::is_uppercase) && self.text.chars().all(char::is_alphabetic)
    }

    fn digits(&self) -> usize {
        self.text.chars().filter(char::is_ascii_digit).count()
    }

    fn is_number(&self) -> bool {
        self.text.chars().all(|c| c.is_ascii_digit())
    }

    /// Không có dấu câu nào ngăn cách với token trước (chỉ dấu cách, xuống dòng).
    fn joined_by_space(&self) -> bool {
        self.sep.chars().all(char::is_whitespace)
    }

    /// Dính liền token trước trong cùng một nhóm số/ký hiệu ("956G2/29B", "29A-123.45").
    fn glued(&self) -> bool {
        !self.sep.is_empty() && self.sep.chars().all(|c| matches!(c, '/' | '-' | '.'))
    }
}

fn tokens(text: &DocumentText, page: usize) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut sep = String::new();
    let mut line = None;
    for (word, w) in text.pages[page].words.iter().enumerate() {
        if line.is_some() {
            sep.push(if line == Some(w.line) { ' ' } else { '\n' });
        }
        line = Some(w.line);
        let chars: Vec<char> = w.text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i].is_alphanumeric() {
                let start = i;
                while i < chars.len() && chars[i].is_alphanumeric() {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                out.push(Tok { word, page, chars: start..i, folded: fold(&text), text, sep: std::mem::take(&mut sep) });
            } else {
                sep.push(chars[i]);
                i += 1;
            }
        }
    }
    out
}

fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect()
}

/// Các đoạn ký tự của một dãy token, gộp theo từ OCR.
fn spans(toks: &[Tok]) -> Vec<WordSpan> {
    let mut out: Vec<WordSpan> = Vec::new();
    for t in toks {
        match out.last_mut() {
            Some(s) if s.page == t.page && s.word == t.word => s.chars.end = t.chars.end,
            _ => out.push(WordSpan { page: t.page, word: t.word, chars: t.chars.clone() }),
        }
    }
    out
}

/// Nhãn `label` (dạng bỏ dấu) bắt đầu ở token `i`; trả về vị trí ngay sau nhãn.
fn label_at(toks: &[Tok], i: usize, label: &[&str]) -> Option<usize> {
    let end = i + label.len();
    (end <= toks.len()
        && toks[i..end].iter().zip(label).all(|(t, l)| t.folded == *l)
        && toks[i + 1..end].iter().all(Tok::joined_by_space))
    .then_some(end)
}

/// Nhãn đầu tiên trong `labels` khớp ở `i` (nhãn dài hơn nên đặt trước).
fn any_label_at(toks: &[Tok], i: usize, labels: &[&[&str]]) -> Option<usize> {
    labels.iter().find_map(|l| label_at(toks, i, l))
}

/// Bỏ qua token `skip` (ví dụ "số") đứng ngay sau nhãn.
fn skip_word(toks: &[Tok], i: usize, skip: &[&str]) -> usize {
    if toks.get(i).is_some_and(|t| skip.contains(&t.folded.as_str())) { i + 1 } else { i }
}

// ---------------------------------------------------------------------------
// Luật

/// Chữ (viết thường, **nguyên dấu**) không bao giờ là một phần tên người. So
/// nguyên dấu vì bỏ dấu thì trùng tên: "phường"/Phương, "huyện"/Huyền,
/// "trong"/Trọng, "họ"/Hồ. Cố ý không có chữ trùng tên như "anh", "thành".
const NOT_NAME: &[&str] = &[
    "không", "chưa", "có", "ông", "bà", "bị", "tòa", "toà", "viện", "trại", "số", "ngày", "người", "các", "tại",
    "và", "cháu", "chị", "em", "nay", "thôn", "xã", "huyện", "tỉnh", "phố", "phường", "quận", "địa", "nơi", "tên",
    "họ", "theo", "trong",
];

fn is_not_name(t: &Tok) -> bool {
    NOT_NAME.contains(&t.text.to_lowercase().as_str())
}

/// Tên người bắt đầu ở `i`: 1–6 chữ viết hoa đầu liền nhau (cho phép xuống dòng).
fn name_at(toks: &[Tok], i: usize, min: usize) -> Option<Range<usize>> {
    let mut j = i;
    while j < toks.len()
        && j - i < 6
        && toks[j].is_capitalized()
        && !is_not_name(&toks[j])
        && (j == i || toks[j].joined_by_space())
    {
        j += 1;
    }
    (j - i >= min).then_some(i..j)
}

/// Kính ngữ "Ông/Bà" đứng trước tên. "Ông" so dạng bỏ dấu vì OCR hay đọc
/// thành "Ong"; "Bà" phải nguyên dấu vì "Ba" cũng là tên người.
fn is_honorific(t: &Tok) -> bool {
    t.folded == "ong" || t.text.to_lowercase() == "bà"
}

/// Bỏ qua kính ngữ hoặc từ xưng hô viết thường đứng giữa nhãn và tên
/// ("Mẹ đẻ: bà …", "cho cháu …"). Không bỏ "Anh" viết hoa vì đó có thể là tên.
fn skip_honorific(toks: &[Tok], i: usize) -> usize {
    match toks.get(i) {
        Some(t) if is_honorific(t) || ["cháu", "anh", "chị", "em"].contains(&t.text.as_str()) => i + 1,
        _ => i,
    }
}

/// Nhãn đứng trước tên người (dạng bỏ dấu).
const NAME_LABELS: &[&[&str]] = &[
    &["nguoi", "co", "quyen", "loi", "nghia", "vu", "lien", "quan"],
    &["nguoi", "bi", "hai"],
    &["nguoi", "lam", "chung"],
    &["nguoi", "dai", "dien"],
    &["ho", "va", "ten"],
    &["ho", "ten"],
    &["bi", "cao"],
    &["bi", "hai"],
    &["luat", "su"],
    &["bo", "de"],
    &["me", "de"],
    &["vo"],
    &["chong"],
];

const ADDRESS_LABELS: &[&[&str]] = &[
    &["noi", "dang", "ky", "ho", "khau", "thuong", "tru"],
    &["noi", "dang", "ky", "thuong", "tru"],
    &["dang", "ky", "ho", "khau", "thuong", "tru"],
    &["dang", "ky", "thuong", "tru"],
    &["noi", "sinh", "va", "cu", "tru"],
    &["noi", "cu", "tru"],
    &["noi", "tam", "tru"],
    &["noi", "sinh"],
    &["noi", "o"],
    &["cho", "o"],
    &["dia", "chi"],
    &["tam", "tru"],
    &["thuong", "tru"],
    &["dkhktt"],
    &["hktt"],
];

/// Nhãn địa chỉ không cần dấu hai chấm theo sau.
const ADDRESS_LABELS_NO_COLON: &[&[&str]] = &[&["cu", "tru", "tai"], &["tru", "tai"]];

/// Từ có thể mở đầu một địa chỉ viết thường.
const PLACE_WORDS: &[&str] = &[
    "thon", "xom", "xa", "so", "to", "ap", "duong", "pho", "phuong", "thi", "tran", "khu", "ban", "lang", "ngo",
    "ngach", "hem", "huyen", "quan", "tinh", "thanh", "tp", "tt", "tx", "cum", "doi", "khom", "can", "nha", "toa",
];

/// Chữ viết tắt mà dấu chấm sau nó không kết thúc địa chỉ ("H. Thanh Oai", "TP. Hà Nội").
const ABBREVIATIONS: &[&str] = &["tp", "tx", "tt", "p", "q", "h", "x", "t"];

/// Nhãn của trường tiếp theo: địa chỉ dừng trước đó.
const FIELD_LABELS: &[&[&str]] = &[
    &["quoc", "tich"],
    &["dan", "toc"],
    &["ton", "giao"],
    &["nghe", "nghiep"],
    &["trinh", "do"],
    &["gioi", "tinh"],
    &["tien", "an"],
    &["tien", "su"],
    &["ten", "goi"],
    &["bo", "de"],
    &["me", "de"],
    &["con", "ong"],
    &["con", "ba"],
    &["so", "giam"],
    &["co", "mat"],
    &["vang", "mat"],
];

const ID_LABELS: &[&[&str]] = &[
    &["can", "cuoc", "cong", "dan"],
    &["chung", "minh", "nhan", "dan"],
    &["can", "cuoc"],
    &["ho", "chieu"],
    &["cccd"],
    &["cmnd"],
    &["cmtnd"],
];

const ACCOUNT_LABELS: &[&[&str]] = &[&["so", "tai", "khoan"], &["tai", "khoan", "so"], &["tai", "khoan"], &["stk"]];

const PLATE_LABELS: &[&[&str]] = &[&["bien", "kiem", "soat"], &["bien", "so"]];

const ORG_LABELS: &[&[&str]] = &[&["doanh", "nghiep", "tu", "nhan"], &["hop", "tac", "xa"], &["cong", "ty"]];

/// Chữ thường được phép nằm trong tên tổ chức.
const ORG_WORDS: &[&str] = &[
    "tnhh", "mtv", "co", "phan", "thuong", "mai", "dich", "vu", "xay", "dung", "dau", "tu", "san", "xuat", "va",
    "nhap", "khau", "van", "tai", "phat", "trien", "cong", "nghe", "mot", "thanh", "vien",
];

fn rules_at(toks: &[Tok], i: usize, found: &mut Vec<(EntityType, Range<usize>)>) {
    use EntityType::*;
    let t = &toks[i];

    // Người: "Ông/Bà" + tên.
    if is_honorific(t)
        && let Some(r) = name_at(toks, i + 1, 2)
    {
        found.push((Person, r));
    }
    // Người: nhãn ("Bị cáo:", "Mẹ đẻ:"…) + (kính ngữ) + tên.
    if let Some(j) = any_label_at(toks, i, NAME_LABELS)
        && let Some(r) = name_at(toks, skip_honorific(toks, j), 2)
    {
        found.push((Person, r));
    }
    // Người: mục đánh số đầu dòng "1/ Tên".
    if t.is_number()
        && t.text.len() <= 2
        && (i == 0 || t.sep.contains('\n'))
        && let Some(next) = toks.get(i + 1)
        && matches!(next.sep.trim(), "/" | "." | ")")
        && let Some(r) = name_at(toks, i + 1, 2)
    {
        found.push((Person, r));
    }
    // Người: tên đứng ngay trước ", sinh năm/ngày".
    if t.folded == "sinh"
        && t.sep.contains(',')
        && toks.get(i + 1).is_some_and(|n| n.folded == "nam" || n.folded == "ngay")
        && let Some(r) = name_before(toks, i)
    {
        found.push((Person, r));
    }

    // Ngày sinh: "sinh năm 1986" (+ nơi sinh "tại …"), "sinh ngày / ngày sinh dd/mm/yyyy".
    if label_at(toks, i, &["sinh", "nam"]).is_some()
        && toks.get(i + 2).is_some_and(|y| y.is_number() && y.text.len() == 4)
    {
        found.push((BirthDate, i + 2..i + 3));
        if toks.get(i + 3).is_some_and(|n| n.folded == "tai" && n.joined_by_space())
            && let Some(r) = address_at(toks, i + 4)
        {
            found.push((Address, r));
        }
    }
    if let Some(j) = any_label_at(toks, i, &[&["sinh", "ngay"], &["ngay", "sinh"]])
        && let Some(r) = number_at(toks, j, 4)
    {
        found.push((BirthDate, r));
    }

    // Địa chỉ: nhãn + ":" + cụm địa chỉ.
    if let Some(j) = any_label_at(toks, i, ADDRESS_LABELS)
        && toks.get(j).is_some_and(|n| n.sep.contains(':'))
        && let Some(r) = address_at(toks, j)
    {
        found.push((Address, r));
    }
    if let Some(j) = any_label_at(toks, i, ADDRESS_LABELS_NO_COLON)
        && let Some(r) = address_at(toks, j)
    {
        found.push((Address, r));
    }

    // Giấy tờ: số giam, CCCD/CMND/hộ chiếu.
    if let Some(j) = label_at(toks, i, &["so", "giam"])
        && let Some(r) = number_at(toks, j, 2)
    {
        found.push((IdNumber, r));
    }
    if let Some(j) = any_label_at(toks, i, ID_LABELS)
        && let Some(r) = number_at(toks, skip_word(toks, j, &["so"]), 6)
    {
        found.push((IdNumber, r));
    }

    // Tài khoản, biển số.
    if let Some(j) = any_label_at(toks, i, ACCOUNT_LABELS)
        && let Some(r) = number_at(toks, skip_word(toks, j, &["so"]), 6)
    {
        found.push((BankAccount, r));
    }
    if let Some(j) = any_label_at(toks, i, PLATE_LABELS)
        && let Some(r) = plate_at(toks, skip_word(toks, j, &["xe"]))
    {
        found.push((LicensePlate, r));
    }

    // Tổ chức: "Công ty/Doanh nghiệp tư nhân/Hợp tác xã" + tên.
    if let Some(j) = any_label_at(toks, i, ORG_LABELS) {
        let mut k = j;
        while k < toks.len()
            && toks[k].joined_by_space()
            && (toks[k].is_capitalized()
                || toks[k].text.chars().all(char::is_uppercase)
                || ORG_WORDS.contains(&toks[k].folded.as_str()))
        {
            k += 1;
        }
        if toks[j..k].iter().any(Tok::is_capitalized) {
            found.push((Organization, i..k));
        }
    }

    // Liên lạc: số điện thoại, email (không cần nhãn).
    if (i == 0 || !toks[i].glued())
        && let Some(r) = phone_at(toks, i)
    {
        found.push((Contact, r));
    }
    if (i == 0 || toks[i - 1].word != t.word)
        && let Some(r) = email_at(toks, i)
    {
        found.push((Contact, r));
    }
}

/// Tên đứng ngay trước token `i` ("Nguyễn Văn A, sinh năm"): cho phép tên một chữ.
fn name_before(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let mut start = i;
    while start > 0
        && i - start < 6
        && toks[start - 1].is_capitalized()
        && !is_not_name(&toks[start - 1])
        && (start == i || toks[start].joined_by_space())
    {
        start -= 1;
    }
    (start < i).then_some(start..i)
}

/// Cụm địa chỉ bắt đầu ở `i`, tới dấu ";", hết câu, nhãn trường tiếp theo,
/// hoặc mục mới đầu dòng.
fn address_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let first = toks.get(i)?;
    if !(first.is_capitalized() || first.is_number() || PLACE_WORDS.contains(&first.folded.as_str())) {
        return None;
    }
    let mut depth = 0i32;
    let mut k = i;
    while k < toks.len() && k - i < 40 {
        let t = &toks[k];
        if k > i {
            let s = &t.sep;
            let after_abbreviation = ABBREVIATIONS.contains(&toks[k - 1].folded.as_str());
            let new_item = s.contains('\n') && s.trim_start().starts_with(['-', '+', '*']);
            depth += s.matches('(').count() as i32 - s.matches(')').count() as i32;
            if s.contains(';') || s.contains(':') || depth < 0 || new_item || (s.contains('.') && !after_abbreviation) {
                break;
            }
            if any_label_at(toks, k, FIELD_LABELS).is_some() {
                break;
            }
        }
        k += 1;
    }
    Some(i..k)
}

/// Nhóm số/ký hiệu dính liền bắt đầu ở `i` ("956G2/29B", "05/06/2001"), có ít
/// nhất `min_digits` chữ số.
fn number_at(toks: &[Tok], i: usize, min_digits: usize) -> Option<Range<usize>> {
    let first = toks.get(i)?;
    if first.digits() == 0 {
        return None;
    }
    let mut k = i + 1;
    while k < toks.len() && toks[k].glued() && toks[k].digits() > 0 {
        k += 1;
    }
    (toks[i..k].iter().map(Tok::digits).sum::<usize>() >= min_digits).then_some(i..k)
}

/// Biển số sau nhãn: các nhóm chữ/số ngăn bởi "-" hoặc "." (OCR hay chèn dấu
/// cách quanh dấu gạch: "29H1 - 123.45"), tối đa 4 nhóm, có cả chữ lẫn số.
fn plate_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let first = toks.get(i)?;
    if first.digits() == 0 {
        return None;
    }
    let mut k = i + 1;
    while k < toks.len() && k - i < 4 && toks[k].digits() > 0 && matches!(toks[k].sep.trim(), "-" | "." | "-.") {
        k += 1;
    }
    let has_letter = toks[i..k].iter().any(|t| t.text.chars().any(char::is_alphabetic));
    (has_letter && toks[i..k].iter().map(Tok::digits).sum::<usize>() >= 3).then_some(i..k)
}

/// Số điện thoại: 10 chữ số bắt đầu bằng 0, hoặc 11 chữ số bắt đầu bằng 84
/// (có thể chia nhóm bằng dấu chấm/gạch).
fn phone_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let r = number_at(toks, i, 10)?;
    let digits: String = toks[r.clone()].iter().map(|t| t.text.as_str()).collect();
    let ok = toks[r.clone()].iter().all(Tok::is_number)
        && ((digits.len() == 10 && digits.starts_with('0')) || (digits.len() == 11 && digits.starts_with("84")));
    ok.then_some(r)
}

/// Email: cả từ OCR có chứa "@".
fn email_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let word = toks[i].word;
    let end = i + toks[i..].iter().take_while(|t| t.word == word).count();
    let has_at = toks[i + 1..end].iter().any(|t| t.sep.contains('@'));
    (has_at && end - i >= 3).then_some(i..end)
}

/// Bỏ các đề xuất chồng nhau: giữ đề xuất bắt đầu sớm hơn, rồi dài hơn.
fn resolve(mut found: Vec<(EntityType, Range<usize>)>) -> Vec<(EntityType, Range<usize>)> {
    found.sort_by_key(|(_, r)| (r.start, std::cmp::Reverse(r.end)));
    let mut out: Vec<(EntityType, Range<usize>)> = Vec::new();
    for (t, r) in found {
        if r.is_empty() || out.iter().any(|(_, o)| o.start < r.end && r.start < o.end) {
            continue;
        }
        out.push((t, r));
    }
    out
}
