//! In văn bản OCR đã che chữ, để xem cấu trúc Tài liệu (từ khoá, dấu câu, lỗi
//! OCR) mà không lộ tên, địa chỉ hay số.
//!
//! Làm theo danh sách cho phép, xét từng token (chuỗi chữ/số liền nhau):
//! - có chữ số → `#`;
//! - chữ viết hoa: chỉ giữ khi nằm trong một cụm nhãn cố định ("Quốc tịch",
//!   "Bố đẻ"…) hoặc là kính ngữ ("Ông", "Bà"); vì gần như âm tiết nào cũng có
//!   thể là tên người hay địa danh ("Quốc", "Thư", "Phúc"…);
//! - chữ thường: chỉ giữ khi là từ thông dụng của bản án (hoặc sai một ký tự so
//!   với từ đó, để thấy lỗi OCR);
//! - còn lại → `X`.

use engine::DocumentText;
use unicode_normalization::UnicodeNormalization;

/// Từ thông dụng (chữ thường) của phần lý lịch và thủ tục trong bản án, cáo trạng.
const COMMON: &[&str] = &[
    "sinh", "năm", "ngày", "tháng", "giới", "tính", "tên", "gọi", "khác", "nơi", "và", "cư", "trú", "quốc", "tịch",
    "dân", "tộc", "tôn", "giáo", "nghề", "nghiệp", "trình", "độ", "văn", "hoá", "hóa", "bố", "mẹ", "đẻ", "vợ", "con",
    "chồng", "chưa", "có", "không", "tiền", "án", "sự", "bị", "cáo", "bắt", "tạm", "giữ", "giam", "từ", "hiện",
    "đang", "tại", "trại", "số", "công", "an", "thành", "phố", "tỉnh", "huyện", "xã", "thị", "trấn", "phường",
    "quận", "thôn", "xóm", "tổ", "ấp", "nay", "thuộc", "đăng", "ký", "thường", "địa", "chỉ", "chỗ", "ở", "hộ",
    "khẩu", "lao", "động", "tự", "do", "làm", "ruộng", "thẩm", "phán", "chủ", "tọa", "toạ", "phiên", "tòa", "toà",
    "hội", "nhân", "thư", "kiểm", "sát", "viên", "đại", "diện", "viện", "tham", "gia", "người", "quyền", "lợi",
    "nghĩa", "vụ", "liên", "quan", "hại", "chứng", "luật", "sư", "bào", "chữa", "đoàn", "phòng", "điện", "thoại",
    "căn", "cước", "minh", "chiếu", "cấp", "biển", "soát", "tài", "khoản", "ngân", "hàng", "giấy", "phép", "lái",
    "xe", "ông", "bà", "anh", "chị", "em", "cháu", "các", "của", "cho", "với", "là", "được", "đã", "theo", "về",
    "trong", "ngoài", "sau", "khi", "này", "đó", "vì", "để", "những", "một", "hai", "ba", "xét", "xử", "sơ", "phúc",
    "thẩm", "thụ", "lý", "quyết", "định", "đưa", "vụ", "ra", "hoãn", "đối", "hình", "trực", "tuyến", "điểm", "cầu",
    "trụ", "sở", "khu", "vực", "gồm", "dân", "cơ", "nam", "nữ", "kinh", "việt", "tạm", "trú", "đường", "ngõ",
    "ngách", "hẻm", "tổ", "dân", "bản", "buôn", "làng", "hiệu", "doanh", "nghiệp", "ty", "trách", "nhiệm", "hữu",
    "hạn", "cổ", "phần", "mặt", "vắng", "có", "đơn", "xin",
];

/// Cụm nhãn cố định (chữ thường, không dấu): chữ viết hoa đầu cụm được giữ.
const LABELS: &[[&str; 2]] = &[
    ["quoc", "tich"], ["dan", "toc"], ["ton", "giao"], ["thu", "ky"], ["dai", "dien"], ["nghe", "nghiep"],
    ["trinh", "do"], ["gioi", "tinh"], ["ten", "goi"], ["bo", "de"], ["me", "de"], ["tien", "an"], ["tham", "phan"],
    ["hoi", "tham"], ["kiem", "sat"], ["bi", "cao"], ["bi", "hai"], ["noi", "sinh"], ["noi", "cu"], ["noi", "dang"],
    ["noi", "o"], ["so", "giam"], ["toa", "an"], ["vien", "kiem"], ["nguoi", "co"], ["nguoi", "bi"], ["nguoi", "lam"],
    ["nguoi", "dai"], ["luat", "su"], ["cho", "o"], ["dia", "chi"], ["can", "cuoc"], ["chung", "minh"], ["ngay", "sinh"],
    ["vo", "con"], ["cac", "bi"], ["cac", "hoi"], ["trong", "ngay"], ["nhan", "danh"], ["ban", "an"], ["dieu", "tra"],
    ["cong", "ty"], ["doanh", "nghiep"], ["dang", "ky"],
];

/// Chữ viết hoa luôn được giữ: kính ngữ và từ không thể là tên.
const SAFE_CAPITALS: &[&str] = &["ông", "bà", "không", "các", "trong", "chưa", "có"];

pub fn print(text: &DocumentText) {
    for (p, page) in text.pages.iter().enumerate() {
        println!("===== trang {}", p + 1);
        let mut lines: Vec<(u32, Vec<&str>)> = Vec::new();
        for w in &page.words {
            match lines.last_mut() {
                Some((l, ws)) if *l == w.line => ws.push(&w.text),
                _ => lines.push((w.line, vec![&w.text])),
            }
        }
        for (_, words) in lines {
            println!("{}", mask_line(&words));
        }
    }
}

fn mask_line(words: &[&str]) -> String {
    // Token chữ/số của cả dòng, để xét cụm nhãn qua ranh giới từ.
    let tokens: Vec<String> = words.iter().flat_map(|w| split(w)).filter_map(|p| p.token).collect();
    let mut index = 0;
    let mut out = Vec::new();
    for w in words {
        let mut s = String::new();
        for part in split(w) {
            match part.token {
                None => s.push_str(&part.text),
                Some(t) => {
                    let next = tokens.get(index + 1).map(String::as_str);
                    s.push_str(&mask_token(&t, next));
                    index += 1;
                }
            }
        }
        out.push(s);
    }
    out.join(" ")
}

struct Part {
    text: String,
    token: Option<String>,
}

/// Tách từ thành các đoạn chữ/số (token) và dấu câu xen giữa.
fn split(word: &str) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for c in word.nfc() {
        let alnum = c.is_alphanumeric();
        match parts.last_mut() {
            Some(p) if p.token.is_some() == alnum => {
                p.text.push(c);
                if let Some(t) = &mut p.token {
                    t.push(c);
                }
            }
            _ => parts.push(Part { text: c.to_string(), token: alnum.then(|| c.to_string()) }),
        }
    }
    parts
}

fn mask_token(token: &str, next: Option<&str>) -> String {
    if token.chars().any(|c| c.is_numeric()) {
        return "#".into();
    }
    let lower: String = token.chars().flat_map(char::to_lowercase).collect();
    let capital = token.chars().next().is_some_and(char::is_uppercase);
    let keep = if capital {
        SAFE_CAPITALS.contains(&lower.as_str())
            || next.is_some_and(|n| LABELS.iter().any(|[a, b]| fold(&lower) == *a && fold(n) == *b))
    } else {
        COMMON.iter().any(|c| *c == lower || (lower.chars().count() >= 3 && near(&lower, c)))
    };
    if keep { token.to_string() } else { "X".into() }
}

/// Chữ thường, bỏ dấu, đ → d.
fn fold(s: &str) -> String {
    s.to_lowercase()
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect()
}

/// Khác đúng một ký tự (thay thế), cùng độ dài.
fn near(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    a.len() == b.len() && a.iter().zip(&b).filter(|(x, y)| x != y).count() == 1
}
