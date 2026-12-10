//! Nhận diện tự động bằng luật: Đề xuất Thực thể từ văn bản OCR, dựa vào cấu
//! trúc cố định của phần lý lịch trong bản án, cáo trạng.
//!
//! Văn bản được tách thành token (chuỗi chữ/số liền nhau) kèm "dấu ngăn cách"
//! đứng trước mỗi token (dấu câu, dấu cách, xuống dòng). Mỗi trường dữ liệu có
//! một **dấu hiệu** đứng trước ("Nơi cư trú:", "Bố đẻ:", "sinh năm"). Dấu hiệu
//! được so trên dạng chữ thường bỏ dấu nên chịu được lỗi OCR về dấu ("Mẹ dẻ",
//! "Thâm phán"); dấu hiệu một chữ trùng tên người ("vợ"/Võ) thì so nguyên dấu.
//! Tên người nhận ra nhờ chữ viết hoa đầu và việc không có dấu câu xen giữa.

use std::collections::HashSet;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::{jurisdiction, organization};
use crate::search::{levenshtein, mention_from_spans, merge_spans};
use crate::{DocumentText, EntityType, Mention, fold};

/// Một Lần nhắc được đề xuất che, kèm Nhãn che dự đoán.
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
        for f in drop_overlaps(found) {
            let tokens = f.parts.into_iter().flat_map(|r| toks[r].iter());
            let spans = merge_spans(tokens.map(|t| (t.page, t.word, t.chars.clone())));
            out.push(Suggestion { entity_type: f.entity_type, mention: mention_from_spans(text, spans) });
        }
    }
    out
}

/// Các chữ viết hoa đứng riêng trong Tài liệu (có thể là Tên gọi của một người:
/// "bị cáo Thanh"), mỗi chữ một Lần nhắc, theo thứ tự đọc: không liền
/// (cùng dòng, chỉ cách dấu cách) với chữ viết hoa khác ("Việt Nam", "Hà Nội";
/// trừ kính ngữ, xưng hô, quan hệ đứng trước: "Anh Thanh", "Bố Thành"), không phải đầu một từ ghép
/// quen thuộc ("Thành phố", "An ninh"), không phải giá trị của trường khác
/// ("Giới tính: Nam").
pub(crate) fn lone_capitalized_words(text: &DocumentText) -> Vec<Mention> {
    let pages: Vec<Vec<Tok>> = (0..text.pages.len()).map(|p| tokens(text, p)).collect();
    // Chữ gặp ở dạng viết thường trong Tài liệu là từ thường ngày ("khi", "sau"):
    // viết hoa đầu câu thì không phải họ, chữ viết hoa sau nó vẫn có thể là tên gọi.
    let seen_lowercase: HashSet<&str> = pages.iter().flatten().filter(|t| t.is_lowercase()).map(|t| t.text.as_str()).collect();
    let mut out = Vec::new();
    for (page, toks) in pages.iter().enumerate() {
        for (k, t) in toks.iter().enumerate() {
            let attached = |o: &Tok| o.joined_by_space() && !o.new_line();
            let before = k.checked_sub(1).map(|j| &toks[j]);
            let capital_before = before.is_some_and(|b| {
                let lower = b.lower();
                let addresses_a_person = is_honorific(b)
                    || is_not_name(b)
                    || KINSHIP.contains(&lower.as_str())
                    || RELATIVES.contains(&lower.as_str());
                let opener = (k == 1 || b.sep.contains(['.', '!', '?', ':', ';']))
                    && seen_lowercase.contains(lower.as_str())
                    && !SURNAMES.contains(&lower.as_str());
                attached(t) && b.is_capitalized() && !addresses_a_person && !opener
            });
            // Sau từ địa danh là tên địa danh ("phố Huế", "Xã Phúc"), không phải tên gọi.
            let place_before = before.is_some_and(|b| attached(t) && PLACE_NAME_WORDS.contains(&b.lower().as_str()));
            let next = toks.get(k + 1).filter(|n| attached(n));
            let capital_after = next.is_some_and(Tok::is_capitalized);
            let compound = next.is_some() && any_cue_at(toks, k, COMPOUNDS).is_some();
            let direction = before.is_some_and(|b| DIRECTION_WORDS.contains(&b.text.as_str()));
            let field_value = t.sep.contains(':') && cue_ends_at(toks, k, OTHER_FIELD_CUES);
            if (t.is_capitalized() || t.is_all_caps())
                && !capital_before
                && !capital_after
                && !compound
                && !field_value
                && !direction
                && !place_before
            {
                let spans = merge_spans(std::iter::once((page, t.word, t.chars.clone())));
                out.push(mention_from_spans(text, spans));
            }
        }
    }
    out
}

/// Từ (chữ thường, nguyên dấu) đứng trước tên một địa danh. Nguyên dấu vì bỏ dấu
/// thì trùng từ khác hay tên người ("ban"/"bạn", "quan"/Quân). Không có "tỉnh":
/// cũng là động từ ("tỉnh dậy"), và tên tỉnh từ hai chữ đã không là tên gọi đứng
/// riêng ("tỉnh Bà Rịa": "Rịa" không phải tên).
const PLACE_NAME_WORDS: &[&str] = &[
    "xã", "phường", "huyện", "quận", "phố", "trấn", "thôn", "xóm", "ấp", "ngõ", "ngách", "hẻm", "đường", "tp",
    "tx", "tt",
];

/// Họ người Việt trùng một từ thường ngày ("hồ sơ", "lý do", "vũ khí", "thái độ"):
/// viết hoa đầu câu thì có thể là họ, không coi là chữ đầu câu (so chữ thường, nguyên dấu).
const SURNAMES: &[&str] = &[
    "hồ", "lý", "vũ", "võ", "cao", "thái", "mai", "đào", "đỗ", "lê", "hà", "tô", "lâm", "giang", "chu", "châu",
    "la", "từ", "thân", "đồng", "lương", "lưu", "kiều", "văn", "đoàn", "triệu", "khúc", "lục", "ninh", "hoàng",
];

/// Chữ (viết thường, nguyên dấu) đứng trước tên phương hướng, vùng ("miền Nam", "phía Bắc").
const DIRECTION_WORDS: &[&str] = &["miền", "phía", "hướng", "vùng"];

/// Từ chỉ quan hệ (nguyên dấu) đứng trước tên gọi viết hoa đầu câu ("Bố Thành").
const RELATIVES: &[&str] = &["bố", "mẹ", "cha", "vợ", "chồng", "con"];

/// Từ ghép (bỏ dấu) mở đầu bằng một chữ hay làm tên người: viết hoa ở đầu câu
/// thì không phải tên gọi.
const COMPOUNDS: &[&[&str]] = &[
    &["thanh", "pho"], &["thanh", "vien"], &["thanh", "lap"], &["thanh", "toan"], &["thanh", "khan"],
    &["thanh", "ly"], &["an", "ninh"], &["an", "toan"], &["an", "phi"], &["binh", "thuong"], &["binh", "dang"],
    &["hoa", "giai"], &["hoa", "binh"], &["phuc", "tham"], &["loi", "dung"], &["loi", "ich"], &["tam", "ly"],
    &["nam", "gioi"], &["hai", "quan"], &["minh", "bach"], &["quang", "cao"], &["dung", "cu"], &["hung", "khi"],
    &["nghia", "vu"], &["tien", "an"], &["tien", "su"], &["trung", "binh"], &["trung", "tam"], &["trung", "thuc"],
    &["chinh", "quyen"], &["chinh", "sach"], &["kim", "loai"], &["cong", "an"], &["cong", "ty"], &["cong", "dan"],
];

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

    /// Chữ viết thường hết ("khi", "đồng").
    fn is_lowercase(&self) -> bool {
        self.text.chars().any(char::is_alphabetic) && !self.text.chars().any(char::is_uppercase)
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

/// Như [`cue_at`], nhưng một chữ (từ 4 ký tự) được sai một ký tự vì OCR ("klểm soát").
fn near_cue_at(toks: &[Tok], i: usize, cue: &[&str]) -> Option<usize> {
    let end = i + cue.len();
    let words = toks.get(i..end)?;
    let misread = words.iter().zip(cue).filter(|(t, c)| t.folded != **c).collect::<Vec<_>>();
    let near = match misread.as_slice() {
        [] => true,
        [(t, c)] => c.len() >= 4 && levenshtein(&t.folded, c) <= 1,
        _ => false,
    };
    (near && words[1..].iter().all(Tok::joined_by_space)).then_some(end)
}

/// Tên cơ quan đứng trước một Khu vực (Tòa án, Viện kiểm sát, Thi hành án, Công
/// an, Ủy ban nhân dân) bắt đầu ở `i`; trả về vị trí ngay sau nó. Chịu lỗi OCR:
/// các mảnh liền nhau ghép lại sai một ký tự so với tên từ 5 ký tự ("VK&ND",
/// "THAHS", "ÒA ÁN NHÂN DẦN"); "THA", "T.H.A" viết hoa là Thi hành án ("tha"
/// viết thường là chữ thường ngày).
fn agency_at(toks: &[Tok], i: usize) -> Option<usize> {
    if let Some(end) = any_cue_at(toks, i, jurisdiction::CUES) {
        return Some(end);
    }
    let mut joined = String::new();
    for (k, t) in toks.iter().enumerate().skip(i).take(AGENCY_MAX_TOKENS) {
        let glued = t.sep.chars().all(|c| c.is_whitespace() || matches!(c, '&' | '.'));
        if k > i && (t.new_line() || !glued) {
            break;
        }
        joined.push_str(&t.folded);
        if joined == "tha" && toks[i..=k].iter().all(|t| t.text.chars().all(char::is_uppercase)) {
            return Some(k + 1);
        }
        let near = |cue: &&[&str]| {
            let cue = cue.concat();
            cue.len() >= AGENCY_MIN_LEN_FOR_MISREAD && cue != "congan" && levenshtein(&joined, &cue) <= 1
        };
        if jurisdiction::CUES.iter().any(near) {
            return Some(k + 1);
        }
    }
    None
}

/// Số mảnh tối đa của một tên cơ quan ("thi hành án dân sự" là 5).
const AGENCY_MAX_TOKENS: usize = 6;

/// Tên cơ quan (ghép, bỏ dấu) từ chừng này ký tự mới được sai một ký tự: "tand"
/// sai một ký tự thì trùng quá nhiều chữ khác. "Công an" không bao giờ được sai:
/// sai một ký tự là "Long An" (tên tỉnh).
const AGENCY_MIN_LEN_FOR_MISREAD: usize = 5;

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
    &["giam", "dinh", "vien"],
    &["dieu", "tra", "vien"],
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
const ADDRESS_CUES_NO_COLON: &[&[&str]] =
    &[&["cu", "tru", "tai"], &["dia", "chi", "tai"], &["tru", "tai"], &["o", "tai"]];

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

/// Số nhận diện của xe, điện thoại: cũng là Giấy tờ.
const CODE_CUES: &[&[&str]] = &[&["so", "khung"], &["so", "may"], &["imei"]];

/// Số đứng sau những dấu hiệu này không phải số điện thoại.
const NOT_PHONE_CUES: &[&[&str]] = &[&["ma", "so", "thue"], &["ma", "so", "doanh", "nghiep"], &["mst"]];

/// Đơn vị tiền: số đứng trước không phải số điện thoại.
const CURRENCY: &[&str] = &["dong", "d", "vnd", "usd"];

/// Chữ thường được phép nằm trong tên tổ chức.
const ORG_WORDS: &[&str] = &[
    "tnhh", "mtv", "co", "phan", "thuong", "mai", "dich", "vu", "xay", "dung", "dau", "tu", "san", "xuat", "nhap",
    "khau", "van", "tai", "phat", "trien", "cong", "nghe", "mot", "thanh", "vien", "nong", "nghiep", "giao",
];

/// "chi nhánh" sau tên tổ chức: tên chi nhánh đi kèm (xem [`branch_end`]).
const BRANCH: &[&str] = &["chi", "nhanh"];

/// Chữ (viết thường, **nguyên dấu**) không bao giờ là một phần tên người. So
/// nguyên dấu vì bỏ dấu thì trùng tên: "phường"/Phương, "huyện"/Huyền,
/// "trong"/Trọng, "họ"/Hồ. Cố ý không có chữ trùng tên như "anh", "thành", "chi",
/// "công", "trung". Có cả đơn vị của cơ quan ("Phòng Thi hành án", "Cục", "Đội").
const NOT_NAME: &[&str] = &[
    "không", "chưa", "có", "ông", "bà", "bị", "tòa", "toà", "viện", "trại", "số", "ngày", "người", "các", "tại",
    "và", "cháu", "chị", "em", "nay", "thôn", "xã", "huyện", "tỉnh", "phố", "phường", "quận", "địa", "nơi", "tên",
    "họ", "theo", "trong", "rịa", "phòng", "cục", "đội",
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
    name_from(toks, i, 2)
}

/// Như [`name_at`], với ít nhất `min` chữ. Từ xưng hô viết hoa mở đầu một họ tên
/// từ ba chữ ("Anh Nguyễn Văn Trường") không thuộc tên: không có họ nào như thế, và
/// để nó trong giá trị thì Che đồng loạt không tìm ra các chỗ chỉ ghi họ tên.
fn name_from(toks: &[Tok], i: usize, min: usize) -> Option<Range<usize>> {
    let mut j = i;
    while j < toks.len() && j - i < 6 && continues_name(toks, i, j) {
        j += 1;
    }
    let r = without_term_of_address(toks, i..j);
    (r.len() >= min).then_some(r)
}

/// Bỏ từ xưng hô mở đầu một họ tên từ ba chữ ("Anh Nguyễn Văn Trường").
fn without_term_of_address(toks: &[Tok], r: Range<usize>) -> Range<usize> {
    if r.len() >= 3 && is_term_of_address(&toks[r.start]) { r.start + 1..r.end } else { r }
}

/// Kính ngữ hoặc từ xưng hô, viết hoa hay thường ("Ông", "Anh", "chị").
fn is_term_of_address(t: &Tok) -> bool {
    is_honorific(t) || KINSHIP.contains(&t.lower().as_str())
}

/// Tên người (cả tên một chữ) ngay sau kính ngữ, từ xưng hô hay "tên là", có
/// thể sau dấu hai chấm ("con ông: …") hoặc trong ngoặc kép. Không nhận chức danh, tên cơ quan, tổ chức hay tên tỉnh
/// viết hoa ("anh Công an xã", "ông Chủ tịch", "em Hà Nội"). `new_line`: tên một
/// chữ được bắt đầu ở dòng sau (từ xưng hô viết thường giữa câu chắc chắn hơn kính
/// ngữ viết hoa, vốn có thể đứng cuối dòng trước một đề mục).
fn name_after_kinship(toks: &[Tok], j: usize, new_line: bool) -> Option<Range<usize>> {
    let first = toks.get(j)?;
    let not_a_name = any_cue_at(toks, j, TITLES).is_some()
        || any_cue_at(toks, j, jurisdiction::CUES).is_some()
        || any_cue_at(toks, j, organization::CUES).is_some();
    if !marks_in(first, &["", ":", "“", "\"", ":“"]) || not_a_name {
        return None;
    }
    let r = name_from(toks, j, if first.new_line() && !new_line { 2 } else { 1 })?;
    (province_at(toks, j) != Some(r.len())).then_some(r)
}

/// Chức danh, cấp bậc viết hoa (bỏ dấu) đứng sau xưng hô, không phải tên người.
const TITLES: &[&[&str]] = &[
    &["chu", "tich"],
    &["chanh", "an"],
    &["tham", "phan"],
    &["kiem", "sat"],
    &["thu", "ky"],
    &["hoi", "tham"],
    &["luat", "su"],
    &["giam", "doc"],
    &["giam", "dinh"],
    &["dieu", "tra"],
    &["can", "bo"],
    &["bac", "si"],
    &["dai", "uy"],
    &["thuong", "uy"],
    &["trung", "uy"],
    &["thieu", "uy"],
    &["dai", "ta"],
    &["thuong", "ta"],
    &["trung", "ta"],
    &["thieu", "ta"],
    &["truong"],
    &["pho"],
];

/// Từ xưng hô (so chữ thường, nguyên dấu) đứng trước tên người. Viết hoa thì chỉ
/// mở đầu tên khi không đứng liền sau một chữ viết hoa ("Nguyễn Anh Tuấn": "Anh" là
/// tên đệm).
const KINSHIP: &[&str] = &["anh", "chị", "em", "cháu", "ông", "bà", "cô", "chú", "bác", "cậu", "dì"];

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
    Some(without_term_of_address(toks, start..i))
}

/// Chức danh bắt đầu ở `k` (sau gạch ngang trong khối chữ ký). "Trưởng", "Phó" phải
/// nguyên dấu: bỏ dấu thì trùng "Trường" (học), "Phố".
fn title_at(toks: &[Tok], k: usize) -> bool {
    match TITLES.iter().find(|c| cue_at(toks, k, c).is_some()) {
        Some(&&[single]) if matches!(single, "truong" | "pho") => matches!(toks[k].lower().as_str(), "trưởng" | "phó"),
        Some(_) => true,
        None => false,
    }
}

/// Ngay trước token `i` (sau dấu hai chấm) là tên một cơ quan, cấp hành chính và địa
/// danh ("công an xã Phú Minh:", "Viện kiểm sát nhân dân khu vực 10:").
fn after_agency_and_place(toks: &[Tok], i: usize) -> bool {
    (i.saturating_sub(AGENCY_AND_PLACE_MAX_TOKENS)..i).any(|k| {
        agency_at(toks, k).is_some_and(|j| j < i && (any_cue_at(toks, j, jurisdiction::DIVISIONS).is_some() || khu_vuc_at(toks, j).is_some()))
    })
}

/// Số chữ tối đa của cụm "cơ quan + cấp + địa danh" trước dấu hai chấm.
const AGENCY_AND_PLACE_MAX_TOKENS: usize = 8;

/// "sinh" là đầu dấu hiệu ngày sinh, không phải một phần từ khác ("phát sinh",
/// "học sinh"): đứng đầu dòng, sau dấu câu, hoặc ngay sau một tên.
fn birth_cue_start(toks: &[Tok], i: usize) -> bool {
    let t = &toks[i];
    i == 0 || t.sep.contains([',', ';', ':', '(', '\n']) || toks[i - 1].is_capitalized()
}

/// Một Đề xuất tìm được, theo vị trí token.
struct Found {
    entity_type: EntityType,
    /// Các đoạn token: một Lần nhắc có thể gồm nhiều đoạn không liền nhau.
    parts: Vec<Range<usize>>,
}

impl Found {
    fn new(entity_type: EntityType, part: Range<usize>) -> Self {
        Found { entity_type, parts: vec![part] }
    }
}

fn rules_at(toks: &[Tok], i: usize, found: &mut Vec<Found>) {
    use EntityType::*;
    let t = &toks[i];

    // Người: "Ông/Bà", hay từ xưng hô viết hoa đầu câu ("Chị Lan"), + tên (cả tên
    // một chữ: "Ông Hùng").
    // Token `i` không nằm giữa một tên: không có chữ viết hoa liền trước ("Nguyễn
    // Anh Tuấn": "Anh" là tên đệm).
    let opens_name = !(i > 0 && toks[i - 1].is_capitalized() && t.joined_by_space());
    // Sau chữ chỉ cấp, đường phố là địa danh, có khi mang tên người hay mở đầu bằng
    // từ xưng hô ("phường Trần Phú", "huyện Anh Sơn", "xã Bà Điểm").
    let after_place_word = i > 0 && PLACE_NAME_WORDS.contains(&toks[i - 1].lower().as_str());
    if !after_place_word && (is_honorific(t) || (t.is_capitalized() && is_term_of_address(t) && opens_name))
        && let Some(r) = name_after_kinship(toks, i + 1, false)
    {
        found.push(Found::new(Person, r));
    }
    // Người: dấu hiệu ("Bị cáo:", "Mẹ đẻ:", "Vợ:"…) + (kính ngữ) + tên.
    let name_cue = any_cue_at(toks, i, NAME_CUES)
        .or_else(|| (EXACT_NAME_CUES.contains(&t.lower().as_str()) && colon_after(toks, i + 1)).then_some(i + 1));
    if let Some(j) = name_cue
        && let Some(r) = name_at(toks, skip_honorific(toks, j))
    {
        found.push(Found::new(Person, r));
    }
    // Người trong thân bài: từ xưng hô viết thường + tên, cả tên một chữ ("anh
    // Tuấn", "cháu Lê Văn Minh"); "tên (là)" + tên, có thể trong ngoặc kép.
    let name_start = if KINSHIP.contains(&t.text.as_str()) {
        Some(i + 1)
    } else if t.lower() == "đồng" && toks.get(i + 1).is_some_and(|n| n.text == "chí" && n.joined_by_space()) {
        // "chữ ký của đồng chí Nguyễn Văn An".
        Some(i + 2)
    } else if t.text == "tên" {
        Some(skip_word(toks, i + 1, &["la"]))
    } else {
        None
    };
    if let Some(j) = name_start
        && let Some(r) = name_after_kinship(toks, j, true)
    {
        found.push(Found::new(Person, r));
    }

    // Người ở khối chữ ký, danh sách người chứng kiến: họ tên (từ hai chữ) mở đầu
    // ở đây, không phải chức danh, và ngay sau là gạch ngang + chức danh ("Lê Thị
    // Hoa -- giám định viên"), hoặc ngay trước là dấu hai chấm đóng cụm cơ quan + cấp
    // + địa danh ("của công an xã Phú Minh: Nguyễn Văn An;").
    if opens_name
        && !after_place_word
        && any_cue_at(toks, i, TITLES).is_none()
        && let Some(r) = name_at(toks, i)
        && !toks[r.clone()].iter().all(Tok::is_all_caps)
        && province_at(toks, i) != Some(r.len())
    {
        let before_title = toks.get(r.end).is_some_and(|n| n.sep.contains(['-', '–', '—'])) && title_at(toks, r.end);
        if before_title || (t.sep.contains(':') && after_agency_and_place(toks, i)) {
            found.push(Found::new(Person, r));
        }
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
        found.push(Found::new(Person, r));
    }
    // Người: tên đứng ngay trước ", sinh năm/ngày".
    if t.folded == "sinh"
        && t.sep.contains(',')
        && toks.get(i + 1).is_some_and(|n| n.folded == "nam" || n.folded == "ngay")
        && let Some(r) = name_before(toks, i)
    {
        found.push(Found::new(Person, r));
    }

    // Nơi sinh "tại …" ngay sau ngày sinh ("sinh năm 1986", "sinh ngày / ngày sinh
    // dd/mm/yyyy hoặc dd tháng mm năm yyyy"). Bản thân ngày sinh không Đề xuất:
    // người dùng không che nó (dữ liệu chuẩn), muốn che thì đánh dấu tay.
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
        if toks.get(place).is_some_and(|n| n.folded == "tai" && marks_in(n, &["", ","]))
            && let Some(a) = address_at(toks, place + 1)
        {
            found.push(Found::new(Address, a));
        }
    }

    // Địa chỉ: dấu hiệu + ":" + cụm địa chỉ.
    if let Some(j) = any_cue_at(toks, i, ADDRESS_CUES)
        && colon_after(toks, j)
        && let Some(r) = address_at(toks, j)
    {
        found.push(Found::new(Address, r));
    }
    if let Some(j) = any_cue_at(toks, i, ADDRESS_CUES_NO_COLON)
        && let Some(r) = address_at(toks, j)
    {
        found.push(Found::new(Address, r));
    }
    // "tại:" (nơi sinh khi OCR đọc hỏng năm sinh: "sinh năm 19(86 tại: …").
    if t.folded == "tai"
        && colon_after(toks, i + 1)
        && let Some(r) = address_at(toks, i + 1)
    {
        found.push(Found::new(Address, r));
    }
    // Địa chỉ không có dấu hiệu, trong thân bài: "thôn Phú Mỹ, xã Tân Lập", "ngõ 12 phố Huế".
    if STREET_WORDS.contains(&t.text.as_str())
        && let Some(end) = chain_end(toks, i, Chain::Address)
    {
        found.push(Found::new(Address, i..end));
    }

    // Giấy tờ: số giam, CCCD/CMND/hộ chiếu.
    if let Some(j) = cue_at(toks, i, &["so", "giam"])
        && let Some(r) = number_at(toks, j, 2, 20)
    {
        found.push(Found::new(IdNumber, r));
    }
    if let Some(j) = any_cue_at(toks, i, ID_CUES)
        && let Some(r) = number_at(toks, skip_word(toks, j, &["so"]), 6, 12)
    {
        found.push(Found::new(IdNumber, r));
    }

    // Số văn bản: "Bản án số: 123/2025/HS-ST", "thụ lý số 45/2025/TLST - HS".
    if t.folded == "so"
        && !LEGAL_DOCUMENTS.iter().any(|c| (1..=4).any(|back| i >= back && cue_at(toks, i - back, c).is_some()))
        && let Some(r) = document_number_at(toks, i + 1)
    {
        found.push(Found::new(DocumentNumber, r));
    }

    // Giấy tờ: số khung, số máy của xe, IMEI của điện thoại ("IMEI 1: …").
    if let Some(j) = any_cue_at(toks, i, CODE_CUES) {
        let label_number = toks.get(j).is_some_and(|n| n.is_number() && n.text.len() == 1 && colon_after(toks, j + 1));
        let value = j + usize::from(label_number);
        if phone_at(toks, value).is_none()
            && let Some(r) = number_at(toks, value, 4, 25)
        {
            found.push(Found::new(IdNumber, r));
        }
    }

    // Giấy tờ: tài khoản, biển số.
    if let Some(j) = any_cue_at(toks, i, ACCOUNT_CUES)
        && let Some(r) = number_at(toks, skip_word(toks, j, &["so"]), 6, 20)
    {
        found.push(Found::new(IdNumber, r));
    }
    if let Some(j) = PLATE_CUES.iter().find_map(|c| near_cue_at(toks, i, c))
        && let Some(r) = plate_at(toks, skip_word(toks, skip_word(toks, j, &["xe"]), &["so"]))
    {
        found.push(Found::new(IdNumber, r));
    }

    // Khu vực: địa danh sau tên Tòa án, Viện kiểm sát, Thi hành án, Công an, Ủy ban
    // nhân dân (tên cơ quan vẫn để nhìn thấy). Địa danh đứng riêng trong thân bài
    // không phải Khu vực.
    if let Some(j) = agency_at(toks, i) {
        if let Some(end) = location_end(toks, j, false) {
            push_jurisdiction(toks, j..end, found);
        } else if toks[i].is_all_caps()
            && (i == 0 || toks[i].new_line())
            && let Some(k) = (j..toks.len()).find(|&k| toks[k].new_line())
            && let Some(end) = location_end(toks, k, true)
        {
            // Tiêu đề hai cột: "TÒA ÁN NHÂN DÂN  CỘNG HÒA…" / "KHU VỰC 10- HÀ NỘI  Độc lập…".
            // Tên cơ quan phải mở đầu dòng: viết tắt giữa câu ("của VKSND, cơ quan" /
            // "huyện Gia Lâm") không với tới địa danh đầu dòng sau.
            push_jurisdiction(toks, k..end, found);
        }
    }

    // Tổ chức: "Công ty/Doanh nghiệp tư nhân/Hợp tác xã/Ngân hàng" + tên.
    if let Some(j) = any_cue_at(toks, i, organization::CUES)
        && let Some(r) = organization_at(toks, i, j)
    {
        found.push(Found::new(Organization, r));
    }

    // Giấy tờ: số điện thoại, email (không cần dấu hiệu).
    if (i == 0 || !t.in_number_group() || toks[i - 1].digits() == 0)
        && !cue_ends_at(toks, i, NOT_PHONE_CUES)
        && let Some(r) = phone_at(toks, i)
    {
        found.push(Found::new(IdNumber, r));
    }
    if (i == 0 || toks[i - 1].word != t.word)
        && let Some(r) = email_at(toks, i)
    {
        found.push(Found::new(IdNumber, r));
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
            // Dấu chấm kết thúc câu khi có dấu cách theo sau; "B2.05" thì không,
            // dấu phẩy OCR đọc thành chấm trước một cấp viết thường ("thôn Đông. xã") cũng không.
            let next_level = toks[k].text.chars().next().is_some_and(char::is_lowercase)
                && level_at(toks, k, Chain::Address, true).is_some();
            let sentence_end =
                s.contains('.') && s.contains(char::is_whitespace) && !after_abbreviation && !next_level;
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

/// Văn bản quy phạm pháp luật: công khai, số của nó không phải Số văn bản cần che.
const LEGAL_DOCUMENTS: &[&[&str]] =
    &[&["nghi", "quyet"], &["nghi", "dinh"], &["thong", "tu"], &["phap", "lenh"], &["chi", "thi"], &["luat"]];

/// Số văn bản bắt đầu ở `i` (ngay sau "số"): các nhóm số và mã viết hoa nối
/// bằng "/", "-", "." (có thể có dấu cách hoặc xuống dòng sau dấu nối), có ít
/// nhất một "/" và một năm hoặc mã ("123/2025/HS-ST", "30/CT - VKS-HS"); hoặc
/// một số đứng trước "ngày" ("Quyết định số 15 ngày …"). Không nhận số nhà
/// ("số 12/3") hay số thứ tự ("Trại tạm giam số 01- Công an").
fn document_number_at(toks: &[Tok], i: usize) -> Option<Range<usize>> {
    let first = toks.get(i).filter(|t| t.is_number())?;
    let is_code = |t: &Tok| t.text.chars().count() >= 2 && t.text.chars().all(|c| c.is_uppercase() || c.is_ascii_digit());
    let is_year = |t: &Tok| t.is_number() && t.text.len() == 4 && (t.text.starts_with("19") || t.text.starts_with("20"));
    let (mut slash, mut year_or_code) = (false, false);
    let mut k = i + 1;
    while let Some(t) = toks.get(k) {
        let marks: String = t.sep.chars().filter(|c| !c.is_whitespace()).collect();
        let linked = !marks.is_empty() && marks.chars().all(|c| matches!(c, '/' | '-' | '–' | '—' | '.'));
        if !(linked && (t.is_number() || is_code(t))) {
            break;
        }
        slash |= marks.contains('/');
        year_or_code |= is_year(t) || (is_code(t) && !t.is_number());
        k += 1;
    }
    let shaped = slash && year_or_code;
    let before_date = k == i + 1
        && first.text.len() <= 5
        && toks.get(k).is_some_and(|n| n.folded == "ngay" && n.joined_by_space());
    (shaped || before_date).then_some(i..k)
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

/// Tên tổ chức sau dấu hiệu (kể cả dấu hiệu), kèm chi nhánh. Ngân hàng Nhà
/// nước là cơ quan nhà nước, không phải Tổ chức.
fn organization_at(toks: &[Tok], cue_start: usize, j: usize) -> Option<Range<usize>> {
    if toks[cue_start].folded == "ngan" && cue_at(toks, j, &["nha", "nuoc"]).is_some() {
        return None;
    }
    let k = organization_name_end(toks, j, false);
    toks[j..k].iter().any(Tok::is_capitalized).then(|| cue_start..branch_end(toks, k).unwrap_or(k))
}

/// Hết tên tổ chức (hay tên chi nhánh) bắt đầu ở `j`: chữ viết hoa, chữ thường
/// quen thuộc ("thương mại", "nông thôn"), "&", "và" nối hai phần tên, "Số 1"
/// (`numbered`: số đứng đâu cũng được, như "Sở giao dịch 1"). Dừng trước "chi
/// nhánh".
fn organization_name_end(toks: &[Tok], j: usize, numbered: bool) -> usize {
    let mut k = j;
    while k < toks.len() && cue_at(toks, k, BRANCH).is_none() {
        let t = &toks[k];
        let after = |w: &str| k > 0 && toks[k - 1].folded == w;
        let sep_ok = t.joined_by_space() || t.sep.trim() == "&";
        let word_ok = t.is_capitalized()
            || t.text.chars().all(char::is_uppercase)
            || ORG_WORDS.contains(&t.folded.as_str())
            || (t.folded == "thon" && after("nong"))
            || (t.is_number() && (numbered || after("so")))
            || (t.folded == "va"
                && toks.get(k + 1).is_some_and(Tok::is_capitalized)
                && any_cue_at(toks, k + 1, organization::CUES).is_none());
        if !(sep_ok && word_ok) {
            break;
        }
        k += 1;
    }
    k
}

/// Chi nhánh ngay sau tên tổ chức ("… chi nhánh Gia Lâm", "… - Chi nhánh huyện
/// Gia Lâm", "… chi nhánh Sở giao dịch 1"): vị trí ngay sau tên chi nhánh.
fn branch_end(toks: &[Tok], k: usize) -> Option<usize> {
    let after = cue_at(toks, k, BRANCH).filter(|_| dash_or_comma(&toks[k]))?;
    let name = division_at(toks, after, false).unwrap_or(after);
    let end = organization_name_end(toks, name, true);
    toks[name..end].iter().any(Tok::is_capitalized).then_some(end)
}

/// Khu vực `place`, trừ cấp tỉnh đứng riêng ("thành phố Hà Nội", "tỉnh Bắc Ninh")
/// và họ tên người đứng sau chữ chỉ cấp ("Trưởng Công an xã Nguyễn Văn Hùng").
fn push_jurisdiction(toks: &[Tok], place: Range<usize>, found: &mut Vec<Found>) {
    let text: Vec<&str> = toks[place.clone()].iter().map(|t| t.text.as_str()).collect();
    if !jurisdiction::is_provincial(&text.join(" ")) && !names_a_person(toks, &place) {
        found.push(Found::new(EntityType::Jurisdiction, place));
    }
}

/// Sau chữ chỉ cấp là họ tên người chứ không phải tên địa danh: từ ba chữ, chữ
/// thứ hai là tên đệm "Văn", "Thị" ("xã Nguyễn Văn Hùng"; còn "phường Trần Phú"
/// là địa danh).
fn names_a_person(toks: &[Tok], place: &Range<usize>) -> bool {
    let Some(name) = division_at(toks, place.start, false) else { return false };
    let words = &toks[name..place.end];
    words.len() >= 3 && matches!(words[1].folded.as_str(), "van" | "thi")
}

/// Chữ chỉ cấp bắt đầu ở `k`; trả về vị trí ngay sau nó.
/// `follows`: cấp này đi sau một cấp khác, nên nhận cả chữ viết tắt một ký tự.
fn division_at(toks: &[Tok], k: usize, follows: bool) -> Option<usize> {
    any_cue_at(toks, k, jurisdiction::DIVISIONS).or_else(|| {
        let dotted = toks.get(k + 1).is_some_and(|n| n.sep.contains('.'));
        let abbreviation = jurisdiction::DIVISION_ABBREVIATIONS.contains(&toks.get(k)?.folded.as_str());
        (follows && dotted && abbreviation).then_some(k + 1)
    })
}

/// "khu vực" (hoặc "KV") ở `j`, cho phép OCR đọc sai một ký tự ở một trong hai chữ ("kbu vực").
fn khu_vuc_at(toks: &[Tok], j: usize) -> Option<usize> {
    if toks.get(j)?.folded == "kv" {
        return Some(j + 1);
    }
    let (a, b) = (toks.get(j)?, toks.get(j + 1)?);
    (jurisdiction::is_khu_vuc(&a.folded, &b.folded) && b.joined_by_space()).then_some(j + 2)
}

/// Địa danh sau tên cơ quan: "khu vực 10 - Hà Nội", "khu vực 10, thành phố Hà
/// Nội", "xã/huyện/tỉnh/thành phố/TP. X". Trả về vị trí ngay sau địa danh; không
/// có địa danh thì `None` ("Tòa án nhân dân tối cao" hay "các Tòa án nhân dân"
/// không chỉ ra cơ quan cụ thể nào). `at_line_start`: địa danh bắt đầu ở đầu
/// một dòng khác (tiêu đề hai cột).
fn location_end(toks: &[Tok], j: usize, at_line_start: bool) -> Option<usize> {
    let first = toks.get(j)?;
    if !(at_line_start || first.joined_by_space()) {
        return None;
    }
    let Some(k) = khu_vuc_at(toks, j) else { return chain_end(toks, j, Chain::Jurisdiction) };
    toks.get(k).filter(|t| t.is_number() && t.joined_by_space())?;
    // Sau số khu vực có thể có tên tỉnh, kèm hoặc không kèm "thành phố/tỉnh",
    // nối bằng gạch (OCR đọc ra đủ kiểu: "-", "—", "—-"), phẩy hoặc dấu cách.
    let after = k + 1;
    let province = match toks.get(after) {
        // Khu vực quân sự: "khu vực 1 Quân khu 7" (quân khu không phải tỉnh).
        _ if cue_at(toks, after, &["quan", "khu"]).is_some() => after,
        Some(t) if dash_or_comma(t) => chain_end(toks, after, Chain::Jurisdiction).unwrap_or_else(|| place_name_end(toks, after)),
        _ => after,
    };
    Some(province.max(after))
}

/// Chữ (viết thường, nguyên dấu) mở đầu cấp dưới xã của một địa chỉ. "tổ" chỉ
/// nhận kèm số ("tổ 5"), vì "tổ Công tác" không phải địa chỉ.
const STREET_WORDS: &[&str] = &["thôn", "xóm", "ấp", "ngõ", "ngách", "hẻm", "đường", "phố", "tổ"];

/// Cụm địa danh nào: Khu vực (từ cấp xã trở lên) hay Địa chỉ (cả cấp dưới xã).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Chain {
    Jurisdiction,
    Address,
}

/// Cấp bắt đầu ở `k`: vị trí ngay sau chữ chỉ cấp, và cấp này có thể đánh số
/// ("thôn 5", "ngõ 12"). `follows`: cấp này đi sau một cấp khác.
fn level_at(toks: &[Tok], k: usize, chain: Chain, follows: bool) -> Option<(usize, bool)> {
    let t = toks.get(k)?;
    let city_street = t.text == "phố" && k > 0 && toks[k - 1].folded == "thanh";
    if chain == Chain::Address && STREET_WORDS.contains(&t.text.as_str()) && !city_street {
        return Some((k + 1, true));
    }
    division_at(toks, k, follows).map(|d| (d, false))
}

/// Tên của cấp bắt đầu ở `d`: số ("thôn 5"), hoặc tên viết hoa.
fn level_name_end(toks: &[Tok], d: usize, numbered: bool) -> usize {
    match toks.get(d) {
        Some(t) if numbered && t.digits() > 0 && t.joined_by_space() => d + 1,
        Some(_) if toks[d - 1].text == "tổ" => d,
        _ => place_name_end(toks, d),
    }
}

/// Cụm địa danh bắt đầu bằng một cấp ở `start`, kèm các cấp nối sau nó bằng
/// dấu cách, phẩy hay gạch; dừng khi chữ sau không mở đầu một cấp nữa.
fn chain_end(toks: &[Tok], start: usize, chain: Chain) -> Option<usize> {
    let (d, numbered) = level_at(toks, start, chain, false)?;
    let mut end = level_name_end(toks, d, numbered);
    if end == d {
        return None;
    }
    while toks.get(end).is_some_and(dash_or_comma) {
        if let Some((d, numbered)) = level_at(toks, end, chain, true) {
            let next = level_name_end(toks, d, numbered);
            if next == d {
                break;
            }
            end = next;
        } else {
            // Tên tỉnh sau dấu phẩy, gạch, không kèm chữ "tỉnh" ("…, Bà Rịa - Vũng Tàu").
            if !toks[end].joined_by_space()
                && let Some(n) = province_at(toks, end)
            {
                end += n;
            }
            break;
        }
    }
    Some(end)
}

/// Số token của tên tỉnh, thành phố trực thuộc trung ương viết hoa bắt đầu ở `k`.
fn province_at(toks: &[Tok], k: usize) -> Option<usize> {
    let words: Vec<&str> = toks.get(k..)?.iter().take(4).map(|t| t.folded.as_str()).collect();
    let n = jurisdiction::province_len(&words)?;
    toks[k..k + n].iter().all(Tok::is_capitalized).then_some(n)
}

/// Token nối với token trước bằng dấu cách, dấu phẩy, hay một dấu gạch OCR đọc
/// ra đủ kiểu ("-", "–", "—", "—-", "—.").
fn dash_or_comma(t: &Tok) -> bool {
    let marks: String = t.sep.chars().filter(|c| !c.is_whitespace()).collect();
    let dashes = marks.chars().filter(|c| matches!(c, '-' | '–' | '—')).count();
    marks.chars().count() <= 3
        && marks.chars().all(|c| matches!(c, '-' | '–' | '—' | ',' | '.'))
        && (!marks.contains('.') || dashes > 0)
}

/// Tên địa danh bắt đầu ở `start`: chữ viết hoa đầu, cùng kiểu chữ (viết hoa
/// toàn bộ hay chỉ chữ đầu) để không nuốt chữ của cột bên cạnh ("HÀ NỘI Độc
/// lập"). Chữ đầu có thể sau dấu gạch, phẩy, chấm, hoặc ở dòng sau; chữ sau nối
/// bằng dấu cách hoặc gạch ("Bà Rịa - Vũng Tàu"), dừng trước dấu hiệu trường.
fn place_name_end(toks: &[Tok], start: usize) -> usize {
    let Some(first) = toks.get(start) else { return start };
    let first_ok = first.is_capitalized()
        && (dash_or_comma(first) || marks_in(first, &["."]))
        && !starts_field(toks, start)
        && !(first.new_line() && is_not_name(first));
    if !first_ok {
        return start;
    }
    // Tên tỉnh, thành phố trực thuộc trung ương trọn vẹn là hết địa danh: chữ viết
    // hoa sau đó là của cột bên cạnh ("Hà Nội Chủ toạ", "Hà Nội THẩm phán").
    if let Some(n) = province_at(toks, start) {
        return start + n;
    }
    let mut end = start + 1;
    // Tên địa danh mới có một chữ thì được ngắt sang dòng sau ("thành phố Hà" / "Nội").
    while end < toks.len()
        && end - start < 5
        && toks[end].is_capitalized()
        && toks[end].is_all_caps() == first.is_all_caps()
        && (!toks[end].new_line() || end == start + 1)
        && marks_in(&toks[end], &["", "-", "–", "—"])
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
    found.sort_by_key(|f| {
        let start = f.parts.iter().map(|r| r.start).min().unwrap_or(0);
        let len: usize = f.parts.iter().map(|r| r.len()).sum();
        (start, std::cmp::Reverse(len))
    });
    let overlaps = |a: &Found, b: &Found| {
        a.parts.iter().any(|x| b.parts.iter().any(|y| x.start < y.end && y.start < x.end))
    };
    let mut out: Vec<Found> = Vec::new();
    for f in found {
        if f.parts.iter().all(Range::is_empty) || out.iter().any(|o| overlaps(o, &f)) {
            continue;
        }
        out.push(f);
    }
    out
}
