//! Nhận diện tự động bằng luật: Đề xuất Thực thể từ văn bản OCR, dựa vào cấu
//! trúc cố định của phần lý lịch trong bản án, cáo trạng.
//!
//! Văn bản được tách thành token (chuỗi chữ/số liền nhau) kèm "dấu ngăn cách"
//! đứng trước mỗi token (dấu câu, dấu cách, xuống dòng). Mỗi trường dữ liệu có
//! một **dấu hiệu** đứng trước ("Nơi cư trú:", "Bố đẻ:", "sinh năm"). Dấu hiệu
//! được so trên dạng chữ thường bỏ dấu nên chịu được lỗi OCR về dấu ("Mẹ dẻ",
//! "Thâm phán"); dấu hiệu một chữ trùng tên người ("vợ"/Võ) thì so nguyên dấu.
//! Tên người nhận ra nhờ chữ viết hoa đầu và việc không có dấu câu xen giữa.

use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::institution;
use crate::search::{mention_from_spans, merge_spans};
use crate::{DocumentText, EntityType, Mention, fold};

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
        let mut found: Vec<Found> = Vec::new();
        for i in 0..toks.len() {
            rules_at(&toks, i, &mut found);
        }
        for (entity_type, parts) in drop_overlaps(found) {
            let tokens = parts.into_iter().flat_map(|r| toks[r].iter());
            let spans = merge_spans(tokens.map(|t| (t.page, t.word, t.chars.clone())));
            out.push(Suggestion { entity_type, mention: mention_from_spans(text, spans) });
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

    fn is_all_caps(&self) -> bool {
        self.text.chars().count() > 1 && self.text.chars().all(char::is_uppercase)
    }

    fn digits(&self) -> usize {
        self.text.chars().filter(char::is_ascii_digit).count()
    }

    fn is_number(&self) -> bool {
        self.text.chars().all(|c| c.is_ascii_digit())
    }

    fn lower(&self) -> String {
        self.text.to_lowercase()
    }

    /// Không có dấu câu nào ngăn cách với token trước (chỉ dấu cách, xuống dòng).
    fn joined_by_space(&self) -> bool {
        self.sep.chars().all(char::is_whitespace)
    }

    fn new_line(&self) -> bool {
        self.sep.contains('\n')
    }

    /// Nối với token trước trong một dãy số mà OCR có thể chèn dấu cách
    /// ("001 090 012 345", "29 A1 - 123.45"). Chỉ qua dòng mới khi dòng trên
    /// kết thúc bằng dấu nối ("29H1-" xuống dòng "123.45").
    fn in_number_group(&self) -> bool {
        let marks: String = self.sep.chars().filter(|c| !c.is_whitespace()).collect();
        marks.chars().all(|c| matches!(c, '/' | '-' | '.')) && (!self.new_line() || !marks.is_empty())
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

// ---------------------------------------------------------------------------
// Dấu hiệu

/// Dấu hiệu `cue` (dạng bỏ dấu) bắt đầu ở token `i`; trả về vị trí ngay sau nó.
fn cue_at(toks: &[Tok], i: usize, cue: &[&str]) -> Option<usize> {
    let end = i + cue.len();
    (end <= toks.len()
        && toks[i..end].iter().zip(cue).all(|(t, c)| t.folded == *c)
        && toks[i + 1..end].iter().all(Tok::joined_by_space))
    .then_some(end)
}

/// Dấu hiệu đầu tiên trong `cues` khớp ở `i` (dấu hiệu dài hơn nên đặt trước).
fn any_cue_at(toks: &[Tok], i: usize, cues: &[&[&str]]) -> Option<usize> {
    cues.iter().find_map(|c| cue_at(toks, i, c))
}

/// Có dấu hiệu nào trong `cues` kết thúc ngay trước token `end`.
fn cue_ends_at(toks: &[Tok], end: usize, cues: &[&[&str]]) -> bool {
    cues.iter().any(|c| end >= c.len() && cue_at(toks, end - c.len(), c) == Some(end))
}

/// Ngay sau dấu hiệu là dấu hai chấm (OCR hay đọc thành ";" hoặc ".").
fn colon_after(toks: &[Tok], end: usize) -> bool {
    toks.get(end).is_some_and(|t| t.sep.contains([':', ';', '.']))
}

/// Bỏ qua token `skip` (ví dụ "số") đứng ngay sau dấu hiệu.
fn skip_word(toks: &[Tok], i: usize, skip: &[&str]) -> usize {
    if toks.get(i).is_some_and(|t| skip.contains(&t.folded.as_str())) { i + 1 } else { i }
}

/// Dấu hiệu đứng trước tên người.
const NAME_CUES: &[&[&str]] = &[
    &["nguoi", "co", "quyen", "loi", "nghia", "vu", "lien", "quan"],
    &["nguoi", "bi", "hai"],
    &["nguoi", "lam", "chung"],
    &["nguoi", "dai", "dien"],
    &["nguoi", "khoi", "kien"],
    &["nguoi", "bi", "kien"],
    &["nguyen", "don"],
    &["bi", "don"],
    &["ho", "va", "ten"],
    &["ho", "ten"],
    &["bi", "cao"],
    &["bi", "can"],
    &["bi", "hai"],
    &["luat", "su"],
    &["bo", "de"],
    &["me", "de"],
];

/// Dấu hiệu một chữ trùng tên người khi bỏ dấu ("vợ"/Võ): so nguyên dấu, cần ":".
const EXACT_NAME_CUES: &[&str] = &["vợ", "chồng"];

const ADDRESS_CUES: &[&[&str]] = &[
    &["noi", "dang", "ky", "ho", "khau", "thuong", "tru"],
    &["noi", "dang", "ky", "thuong", "tru"],
    &["dang", "ky", "ho", "khau", "thuong", "tru"],
    &["dang", "ky", "thuong", "tru"],
    &["noi", "sinh", "va", "cu", "tru"],
    &["noi", "o", "hien", "nay"],
    &["cho", "o", "hien", "nay"],
    &["noi", "cu", "tru"],
    &["noi", "tam", "tru"],
    &["noi", "dkhktt"],
    &["noi", "hktt"],
    &["noi", "sinh"],
    &["noi", "o"],
    &["cho", "o"],
    &["que", "quan"],
    &["dia", "chi"],
    &["tam", "tru"],
    &["thuong", "tru"],
    &["cu", "tru"],
    &["dkhktt"],
    &["hktt"],
];

/// Dấu hiệu địa chỉ không cần dấu hai chấm theo sau.
const ADDRESS_CUES_NO_COLON: &[&[&str]] = &[&["cu", "tru", "tai"], &["tru", "tai"]];

/// Trường không phải tên người, không phải địa chỉ.
const OTHER_FIELD_CUES: &[&[&str]] = &[
    &["quoc", "tich"],
    &["dan", "toc"],
    &["ton", "giao"],
    &["nghe", "nghiep"],
    &["trinh", "do"],
    &["gioi", "tinh"],
    &["tien", "an"],
    &["tien", "su"],
    &["ten", "goi"],
    &["con", "ong"],
    &["con", "ba"],
    &["so", "giam"],
    &["co", "mat"],
    &["vang", "mat"],
    &["thu", "ky"],
    &["dai", "dien"],
    &["hoi", "tham"],
    &["tham", "phan"],
    &["kiem", "sat"],
    &["sinh", "ngay"],
    &["cccd"],
    &["cmnd"],
    &["cmtnd"],
];

/// Tên người, địa chỉ dừng trước dấu hiệu của trường tiếp theo. Dấu hiệu
/// nhiều chữ chỉ tính khi đứng ở ranh giới (đầu dòng, sau dấu câu), vì giữa câu
/// chúng có thể trùng chữ thường ("Hà Nội" + "Cư trú" bỏ dấu thành "noi cu tru").
fn starts_field(toks: &[Tok], i: usize) -> bool {
    let at_boundary = i == 0 || toks[i].sep.contains(|c: char| c == '\n' || c.is_ascii_punctuation());
    let matches = |cues: &[&[&str]]| {
        cues.iter().any(|c| (c.len() == 1 || at_boundary) && cue_at(toks, i, c).is_some())
    };
    matches(OTHER_FIELD_CUES)
        || matches(NAME_CUES)
        || matches(ADDRESS_CUES)
        || (EXACT_NAME_CUES.contains(&toks[i].lower().as_str()) && colon_after(toks, i + 1))
}

const ID_CUES: &[&[&str]] = &[
    &["can", "cuoc", "cong", "dan"],
    &["chung", "minh", "nhan", "dan"],
    &["can", "cuoc"],
    &["ho", "chieu"],
    &["cccd"],
    &["cmnd"],
    &["cmtnd"],
];

const ACCOUNT_CUES: &[&[&str]] = &[&["so", "tai", "khoan"], &["tai", "khoan", "so"], &["tai", "khoan"], &["stk"]];

const PLATE_CUES: &[&[&str]] = &[&["bien", "kiem", "soat"], &["bien", "so"], &["bks"]];

/// Số đứng sau những dấu hiệu này không phải số điện thoại.
const NOT_PHONE_CUES: &[&[&str]] = &[&["ma", "so", "thue"], &["ma", "so", "doanh", "nghiep"], &["mst"]];

/// Đơn vị tiền: số đứng trước không phải số điện thoại.
const CURRENCY: &[&str] = &["dong", "d", "vnd", "usd"];

const ORG_CUES: &[&[&str]] = &[&["doanh", "nghiep", "tu", "nhan"], &["hop", "tac", "xa"], &["cong", "ty"]];

/// Chữ thường được phép nằm trong tên tổ chức.
const ORG_WORDS: &[&str] = &[
    "tnhh", "mtv", "co", "phan", "thuong", "mai", "dich", "vu", "xay", "dung", "dau", "tu", "san", "xuat", "nhap",
    "khau", "van", "tai", "phat", "trien", "cong", "nghe", "mot", "thanh", "vien",
];

/// Chữ (viết thường, **nguyên dấu**) không bao giờ là một phần tên người. So
/// nguyên dấu vì bỏ dấu thì trùng tên: "phường"/Phương, "huyện"/Huyền,
/// "trong"/Trọng, "họ"/Hồ. Cố ý không có chữ trùng tên như "anh", "thành".
const NOT_NAME: &[&str] = &[
    "không", "chưa", "có", "ông", "bà", "bị", "tòa", "toà", "viện", "trại", "số", "ngày", "người", "các", "tại",
    "và", "cháu", "chị", "em", "nay", "thôn", "xã", "huyện", "tỉnh", "phố", "phường", "quận", "địa", "nơi", "tên",
    "họ", "theo", "trong", "rịa",
];

/// Từ có thể mở đầu một địa chỉ viết thường.
const PLACE_WORDS: &[&str] = &[
    "thon", "xom", "xa", "so", "to", "ap", "duong", "pho", "phuong", "thi", "tran", "khu", "ban", "lang", "ngo",
    "ngach", "hem", "huyen", "quan", "tinh", "thanh", "tp", "tt", "tx", "cum", "doi", "khom", "can", "nha", "toa",
    "phong", "lo", "tang", "chung", "kiot",
];

/// Chữ viết tắt mà dấu chấm sau nó không kết thúc địa chỉ ("H. Thanh Oai", "TP. Hà Nội").
const ABBREVIATIONS: &[&str] = &["tp", "tx", "tt", "p", "q", "h", "x", "t"];

// ---------------------------------------------------------------------------
// Luật

fn is_not_name(t: &Tok) -> bool {
    NOT_NAME.contains(&t.lower().as_str())
}

/// Kính ngữ "Ông/Bà" đứng trước tên. "Ông" so dạng bỏ dấu vì OCR hay đọc
/// thành "Ong"; "Bà" phải nguyên dấu vì "Ba" cũng là tên người.
fn is_honorific(t: &Tok) -> bool {
    t.folded == "ong" || t.lower() == "bà"
}

/// Bỏ qua kính ngữ hoặc từ xưng hô viết thường đứng giữa dấu hiệu và tên
/// ("Mẹ đẻ: bà …", "cho cháu …"). Không bỏ "Anh" viết hoa vì đó có thể là tên.
fn skip_honorific(toks: &[Tok], i: usize) -> usize {
    match toks.get(i) {
        Some(t) if is_honorific(t) || ["cháu", "anh", "chị", "em"].contains(&t.text.as_str()) => i + 1,
        _ => i,
    }
}

/// Một chữ có thể là một phần tên người đứng ở vị trí `j` của tên bắt đầu ở `i`.
fn continues_name(toks: &[Tok], i: usize, j: usize) -> bool {
    let t = &toks[j];
    t.is_capitalized() && !is_not_name(t) && (j == i || (t.joined_by_space() && !starts_field(toks, j)))
}

/// Tên người bắt đầu ở `i`: 2–6 chữ viết hoa đầu liền nhau (cho phép xuống
/// dòng), dừng trước dấu hiệu của trường khác ("Thư ký", "CMND"…).
fn name_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let mut j = i;
    while j < toks.len() && j - i < 6 && continues_name(toks, i, j) {
        j += 1;
    }
    (j - i >= 2).then_some(i..j)
}

/// Tên đứng ngay trước token `i` ("Nguyễn Văn A, sinh năm"): cho phép tên một
/// chữ, nhưng không nhận giá trị của trường khác ("Giới tính: Nam, sinh năm").
fn name_before(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let mut start = i;
    while start > 0 && i - start < 6 {
        let t = &toks[start - 1];
        if !t.is_capitalized() || is_not_name(t) || (start < i && !toks[start].joined_by_space()) {
            break;
        }
        start -= 1;
    }
    if start == i || (toks[start].sep.contains(':') && cue_ends_at(toks, start, OTHER_FIELD_CUES)) {
        return None;
    }
    Some(start..i)
}

/// "sinh" là đầu dấu hiệu ngày sinh, không phải một phần từ khác ("phát sinh",
/// "học sinh"): đứng đầu dòng, sau dấu câu, hoặc ngay sau một tên.
fn birth_cue_start(toks: &[Tok], i: usize) -> bool {
    let t = &toks[i];
    i == 0 || t.sep.contains([',', ';', ':', '(', '\n']) || toks[i - 1].is_capitalized()
}

/// Một Đề xuất tìm được: Loại và các đoạn token (một Lần nhắc có thể gồm nhiều
/// đoạn không liền nhau).
type Found = (EntityType, Vec<Range<usize>>);

fn rules_at(toks: &[Tok], i: usize, found: &mut Vec<Found>) {
    use EntityType::*;
    let t = &toks[i];

    // Người: "Ông/Bà" + tên.
    if is_honorific(t)
        && let Some(r) = name_at(toks, i + 1)
    {
        found.push((Person, vec![r]));
    }
    // Người: dấu hiệu ("Bị cáo:", "Mẹ đẻ:", "Vợ:"…) + (kính ngữ) + tên.
    let name_cue = any_cue_at(toks, i, NAME_CUES)
        .or_else(|| (EXACT_NAME_CUES.contains(&t.lower().as_str()) && colon_after(toks, i + 1)).then_some(i + 1));
    if let Some(j) = name_cue
        && let Some(r) = name_at(toks, skip_honorific(toks, j))
    {
        found.push((Person, vec![r]));
    }
    // Người: mục đánh số đầu dòng "1/ Tên, …" (không nhận đề mục viết hoa "1. VỀ TỘI DANH").
    if t.is_number()
        && t.text.len() <= 2
        && (i == 0 || t.new_line())
        && let Some(next) = toks.get(i + 1)
        && matches!(next.sep.trim(), "/" | "." | ")")
        && let Some(r) = name_at(toks, i + 1)
        && toks.get(r.end).is_some_and(|after| after.sep.contains([',', '(']))
        && !toks[r.clone()].iter().all(Tok::is_all_caps)
    {
        found.push((Person, vec![r]));
    }
    // Người: tên đứng ngay trước ", sinh năm/ngày".
    if t.folded == "sinh"
        && t.sep.contains(',')
        && toks.get(i + 1).is_some_and(|n| n.folded == "nam" || n.folded == "ngay")
        && let Some(r) = name_before(toks, i)
    {
        found.push((Person, vec![r]));
    }

    // Ngày sinh: "sinh năm 1986", "sinh ngày / ngày sinh dd/mm/yyyy hoặc dd tháng mm năm yyyy";
    // kèm nơi sinh "tại …" ngay sau.
    let birth = if t.folded == "sinh" && birth_cue_start(toks, i) {
        match toks.get(i + 1).map(|n| n.folded.as_str()) {
            Some("nam") => toks.get(i + 2).filter(|y| y.is_number() && y.text.len() == 4).map(|_| i + 2..i + 3),
            Some("ngay") => date_at(toks, i + 2),
            _ => None,
        }
    } else if cue_at(toks, i, &["ngay", "sinh"]).is_some() && birth_cue_start(toks, i) {
        date_at(toks, i + 2)
    } else {
        None
    };
    if let Some(r) = birth {
        let place = r.end;
        found.push((BirthDate, vec![r]));
        if toks.get(place).is_some_and(|n| n.folded == "tai" && n.joined_by_space())
            && let Some(a) = address_at(toks, place + 1)
        {
            found.push((Address, vec![a]));
        }
    }

    // Địa chỉ: dấu hiệu + ":" + cụm địa chỉ.
    if let Some(j) = any_cue_at(toks, i, ADDRESS_CUES)
        && colon_after(toks, j)
        && let Some(r) = address_at(toks, j)
    {
        found.push((Address, vec![r]));
    }
    if let Some(j) = any_cue_at(toks, i, ADDRESS_CUES_NO_COLON)
        && let Some(r) = address_at(toks, j)
    {
        found.push((Address, vec![r]));
    }

    // Giấy tờ: số giam, CCCD/CMND/hộ chiếu.
    if let Some(j) = cue_at(toks, i, &["so", "giam"])
        && let Some(r) = number_at(toks, j, 2, 20)
    {
        found.push((IdNumber, vec![r]));
    }
    if let Some(j) = any_cue_at(toks, i, ID_CUES)
        && let Some(r) = number_at(toks, skip_word(toks, j, &["so"]), 6, 12)
    {
        found.push((IdNumber, vec![r]));
    }

    // Tài khoản, biển số.
    if let Some(j) = any_cue_at(toks, i, ACCOUNT_CUES)
        && let Some(r) = number_at(toks, skip_word(toks, j, &["so"]), 6, 20)
    {
        found.push((BankAccount, vec![r]));
    }
    if let Some(j) = any_cue_at(toks, i, PLATE_CUES)
        && let Some(r) = plate_at(toks, skip_word(toks, j, &["xe"]))
    {
        found.push((LicensePlate, vec![r]));
    }

    // Tòa án, Viện kiểm sát: tên kèm địa danh ("… khu vực 10 - Hà Nội", "… tỉnh Bắc Ninh").
    // Khu vực: địa danh sau "Tòa án nhân dân/Viện kiểm sát nhân dân/TAND/VKSND";
    // tên cơ quan vẫn để nhìn thấy.
    if let Some(j) = any_cue_at(toks, i, institution::CUES) {
        if let Some(end) = location_end(toks, j, false) {
            let place = j..end;
            found.push((Jurisdiction, vec![place]));
        } else if toks[i].is_all_caps()
            && let Some(k) = (j..toks.len()).find(|&k| toks[k].new_line())
            && let Some(end) = location_end(toks, k, true)
        {
            // Tiêu đề hai cột: "TÒA ÁN NHÂN DÂN  CỘNG HÒA…" / "KHU VỰC 10- HÀ NỘI  Độc lập…".
            let place = k..end;
            found.push((Jurisdiction, vec![place]));
        }
    }

    // Tổ chức: "Công ty/Doanh nghiệp tư nhân/Hợp tác xã" + tên.
    if let Some(j) = any_cue_at(toks, i, ORG_CUES)
        && let Some(r) = organization_at(toks, i, j)
    {
        found.push((Organization, vec![r]));
    }

    // Liên lạc: số điện thoại, email (không cần dấu hiệu).
    if (i == 0 || !t.in_number_group() || toks[i - 1].digits() == 0)
        && !cue_ends_at(toks, i, NOT_PHONE_CUES)
        && let Some(r) = phone_at(toks, i)
    {
        found.push((Contact, vec![r]));
    }
    if (i == 0 || toks[i - 1].word != t.word)
        && let Some(r) = email_at(toks, i)
    {
        found.push((Contact, vec![r]));
    }
}

/// Ngày tháng năm bắt đầu ở `i`: "05/06/2001", "05 /06/ 2001", "05 tháng 06
/// năm 2001", hoặc chỉ một năm.
fn date_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let first = toks.get(i)?;
    if !first.is_number() {
        return None;
    }
    if toks.get(i + 1).is_some_and(|t| t.folded == "thang")
        && toks.get(i + 2).is_some_and(Tok::is_number)
        && toks.get(i + 3).is_some_and(|t| t.folded == "nam")
        && toks.get(i + 4).is_some_and(Tok::is_number)
    {
        return Some(i..i + 5);
    }
    let mut k = i + 1;
    while k < toks.len() && k - i < 3 && toks[k].is_number() && matches!(toks[k].sep.trim(), "/" | "-" | ".") {
        k += 1;
    }
    (k - i == 3 || first.text.len() == 4).then_some(i..k)
}

/// Cụm địa chỉ bắt đầu ở `i`, tới dấu ";", hết câu, dấu hiệu trường tiếp
/// theo, hoặc mục mới đầu dòng.
fn address_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let first = toks.get(i)?;
    if !(first.is_capitalized() || first.digits() > 0 || PLACE_WORDS.contains(&first.folded.as_str())) {
        return None;
    }
    let mut depth = 0i32;
    let mut k = i;
    while k < toks.len() && k - i < 40 {
        if k > i {
            let s = &toks[k].sep;
            let after_abbreviation = ABBREVIATIONS.contains(&toks[k - 1].folded.as_str());
            // Dấu chấm kết thúc câu khi có dấu cách theo sau; "B2.05" thì không.
            let sentence_end = s.contains('.') && s.contains(char::is_whitespace) && !after_abbreviation;
            let new_item = s.contains('\n') && s.trim_start().starts_with(['-', '+', '*']);
            depth += s.matches('(').count() as i32 - s.matches(')').count() as i32;
            if s.contains(';') || s.contains(':') || depth < 0 || new_item || sentence_end || starts_field(toks, k) {
                break;
            }
        }
        k += 1;
    }
    Some(i..k)
}

/// Dãy số sau dấu hiệu ("956G2/29B", "001 090 012 345"): có ít nhất
/// `min_digits` và không quá `max_digits` chữ số.
fn number_at(toks: &[Tok], i: usize, min_digits: usize, max_digits: usize) -> Option<Range<usize>> {
    let first = toks.get(i)?;
    if first.digits() == 0 {
        return None;
    }
    let mut digits = first.digits();
    let mut k = i + 1;
    while k < toks.len()
        && toks[k].in_number_group()
        && toks[k].digits() > 0
        && digits + toks[k].digits() <= max_digits
    {
        digits += toks[k].digits();
        k += 1;
    }
    (digits >= min_digits).then_some(i..k)
}

/// Biển số sau dấu hiệu: tối đa 5 nhóm chữ/số ("29 A1 - 123.45"), có cả chữ lẫn số.
fn plate_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let first = toks.get(i)?;
    if first.digits() == 0 {
        return None;
    }
    let mut k = i + 1;
    while k < toks.len() && k - i < 5 && toks[k].in_number_group() {
        let t = &toks[k];
        // Nhóm chữ thuần (không số) chỉ nhận khi ngắn như "A", "LD".
        if t.digits() == 0 && !(t.text.len() <= 2 && t.text.chars().all(char::is_uppercase)) {
            break;
        }
        k += 1;
    }
    let has_letter = toks[i..k].iter().any(|t| t.text.chars().any(char::is_alphabetic));
    (has_letter && toks[i..k].iter().map(Tok::digits).sum::<usize>() >= 3).then_some(i..k)
}

/// Số điện thoại: 10 chữ số bắt đầu bằng 0, hoặc 11 chữ số bắt đầu bằng 84;
/// có thể chia nhóm bằng dấu chấm, gạch, dấu cách. Không nhận số tiền.
fn phone_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let first = toks.get(i)?;
    if !first.is_number() || !(first.text.starts_with('0') || first.text.starts_with("84")) {
        return None;
    }
    let mut digits = first.text.clone();
    let mut k = i + 1;
    while k < toks.len()
        && toks[k].is_number()
        && toks[k].in_number_group()
        && digits.len() + toks[k].text.len() <= 11
    {
        digits.push_str(&toks[k].text);
        k += 1;
    }
    let shape = (digits.len() == 10 && digits.starts_with('0')) || (digits.len() == 11 && digits.starts_with("84"));
    let money = toks.get(k).is_some_and(|n| CURRENCY.contains(&n.folded.as_str()));
    (shape && !money).then_some(i..k)
}

/// Email: cả từ OCR có chứa "@".
fn email_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let word = toks[i].word;
    let end = i + toks[i..].iter().take_while(|t| t.word == word).count();
    let has_at = toks[i + 1..end].iter().any(|t| t.sep.contains('@'));
    (has_at && end - i >= 3).then_some(i..end)
}

/// Tên tổ chức sau dấu hiệu (kể cả dấu hiệu): chữ viết hoa, chữ thường quen
/// thuộc ("thương mại"), "&", "và" nối hai phần tên, "Số 1".
fn organization_at(toks: &[Tok], cue_start: usize, j: usize) -> Option<Range<usize>> {
    let mut k = j;
    while k < toks.len() {
        let t = &toks[k];
        let sep_ok = t.joined_by_space() || t.sep.trim() == "&";
        let word_ok = t.is_capitalized()
            || t.text.chars().all(char::is_uppercase)
            || ORG_WORDS.contains(&t.folded.as_str())
            || (t.is_number() && k > 0 && toks[k - 1].folded == "so")
            || (t.folded == "va"
                && toks.get(k + 1).is_some_and(Tok::is_capitalized)
                && any_cue_at(toks, k + 1, ORG_CUES).is_none());
        if !(sep_ok && word_ok) {
            break;
        }
        k += 1;
    }
    toks[j..k].iter().any(Tok::is_capitalized).then_some(cue_start..k)
}

/// Địa danh sau tên cơ quan: "khu vực 10 - Hà Nội", "khu vực 10, thành phố Hà
/// Nội", "tỉnh/thành phố/TP./huyện X". Trả về vị trí ngay sau địa danh; không có
/// địa danh thì `None` ("Tòa án nhân dân tối cao" hay "các Tòa án nhân dân"
/// không chỉ ra cơ quan cụ thể nào). `at_line_start`: địa danh bắt đầu ở đầu
/// một dòng khác (tiêu đề hai cột).
fn location_end(toks: &[Tok], j: usize, at_line_start: bool) -> Option<usize> {
    const DIVISIONS: &[&[&str]] = &[&["thanh", "pho"], &["thi", "xa"], &["tinh"], &["tp"], &["huyen"], &["quan"]];
    let first = toks.get(j)?;
    if !(at_line_start || first.joined_by_space()) {
        return None;
    }
    let (place_start, region_number) = if let Some(k) = cue_at(toks, j, &["khu", "vuc"]) {
        toks.get(k).filter(|t| t.is_number() && t.joined_by_space())?;
        // Sau số khu vực có thể có tên tỉnh, kèm hoặc không kèm "thành phố/tỉnh".
        let after = k + 1;
        let division =
            toks.get(after).filter(|t| marks_in(t, &["", ",", "-"])).and_then(|_| any_cue_at(toks, after, DIVISIONS));
        (division.unwrap_or(after), true)
    } else {
        (any_cue_at(toks, j, DIVISIONS)?, false)
    };
    let end = place_name_end(toks, place_start);
    (end > place_start || region_number).then_some(end)
}

/// Tên địa danh bắt đầu ở `start`: chữ viết hoa đầu, cùng kiểu chữ (viết hoa
/// toàn bộ hay chỉ chữ đầu) để không nuốt chữ của cột bên cạnh ("HÀ NỘI Độc
/// lập"). Chữ đầu có thể sau dấu gạch, phẩy, chấm, hoặc ở dòng sau; chữ sau nối
/// bằng dấu cách hoặc gạch ("Bà Rịa - Vũng Tàu"), dừng trước dấu hiệu trường.
fn place_name_end(toks: &[Tok], start: usize) -> usize {
    let Some(first) = toks.get(start) else { return start };
    let first_ok = first.is_capitalized()
        && marks_in(first, &["", "-", "–", ".", ","])
        && !starts_field(toks, start)
        && !(first.new_line() && is_not_name(first));
    if !first_ok {
        return start;
    }
    let mut end = start + 1;
    while end < toks.len()
        && end - start < 5
        && toks[end].is_capitalized()
        && toks[end].is_all_caps() == first.is_all_caps()
        && !toks[end].new_line()
        && marks_in(&toks[end], &["", "-", "–"])
        && !starts_field(toks, end)
    {
        end += 1;
    }
    end
}

/// Dấu câu (bỏ dấu cách, xuống dòng) đứng trước token là một trong `allowed`.
fn marks_in(t: &Tok, allowed: &[&str]) -> bool {
    let marks: String = t.sep.chars().filter(|c| !c.is_whitespace()).collect();
    allowed.contains(&marks.as_str())
}

/// Bỏ các Đề xuất chồng nhau: giữ Đề xuất bắt đầu sớm hơn, rồi dài hơn.
fn drop_overlaps(mut found: Vec<Found>) -> Vec<Found> {
    let span = |parts: &[Range<usize>]| {
        (parts.iter().map(|r| r.start).min().unwrap_or(0), parts.iter().map(|r| r.len()).sum::<usize>())
    };
    found.sort_by_key(|(_, parts)| {
        let (start, len) = span(parts);
        (start, std::cmp::Reverse(len))
    });
    let overlaps = |a: &[Range<usize>], b: &[Range<usize>]| {
        a.iter().any(|x| b.iter().any(|y| x.start < y.end && y.start < x.end))
    };
    let mut out: Vec<Found> = Vec::new();
    for (t, parts) in found {
        if parts.iter().all(Range::is_empty) || out.iter().any(|(_, o)| overlaps(o, &parts)) {
            continue;
        }
        out.push((t, parts));
    }
    out
}
