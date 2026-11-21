//! In văn bản OCR đã che chữ, để xem cấu trúc Tài liệu (từ khoá, dấu câu)
//! mà không lộ tên, địa chỉ hay số.
//!
//! Làm theo danh sách cho phép, xét từng token (chuỗi chữ/số liền nhau):
//! - từ OCR có chữ số hoặc "@" → che cả từ (`#`, `X`);
//! - chữ viết hoa: chỉ giữ khi là kính ngữ ("Ông", "Bà") hoặc là chữ đầu của
//!   một cụm nhãn cố định khớp **nguyên dấu** với chữ liền sau, không có dấu
//!   câu xen giữa ("Quốc tịch", "Bố đẻ"). Gần như âm tiết nào cũng có thể là
//!   tên người hay địa danh, và bỏ dấu thì tên trùng nhãn ("Trinh, Đỗ" thành
//!   "trinh do" như "Trình độ");
//! - chữ thường: chỉ giữ khi đúng là một từ thông dụng của bản án (không so
//!   gần đúng, vì "tâm" gần "tạm", "hoa" gần "hoá");
//! - còn lại → `X`.

use engine::DocumentText;
use unicode_normalization::UnicodeNormalization;

/// Từ thông dụng (chữ thường, nguyên dấu) của phần lý lịch và thủ tục. Cố ý
/// không có âm tiết hay dùng làm tên, địa danh ("an", "nam", "phúc", "việt"…).
const COMMON: &[&str] = &[
    "sinh", "năm", "ngày", "tháng", "giới", "tính", "tên", "gọi", "khác", "nơi", "và", "cư", "trú", "quốc", "tịch",
    "dân", "tộc", "tôn", "giáo", "nghề", "nghiệp", "trình", "độ", "văn", "hoá", "hóa", "bố", "mẹ", "đẻ", "vợ", "con",
    "chồng", "chưa", "có", "không", "tiền", "án", "sự", "bị", "cáo", "bắt", "tạm", "giữ", "giam", "từ", "hiện",
    "đang", "tại", "trại", "số", "công", "thành", "phố", "tỉnh", "huyện", "xã", "thị", "trấn", "phường", "quận",
    "thôn", "xóm", "tổ", "ấp", "nay", "thuộc", "đăng", "ký", "thường", "địa", "chỉ", "chỗ", "ở", "hộ", "khẩu",
    "lao", "động", "tự", "do", "làm", "ruộng", "thẩm", "phán", "chủ", "tọa", "toạ", "phiên", "tòa", "toà", "hội",
    "thư", "kiểm", "sát", "viên", "diện", "viện", "tham", "gia", "người", "quyền", "lợi", "nghĩa", "vụ", "liên",
    "quan", "hại", "chứng", "luật", "sư", "bào", "chữa", "đoàn", "phòng", "điện", "thoại", "căn", "cước", "chiếu",
    "cấp", "biển", "soát", "tài", "khoản", "ngân", "hàng", "giấy", "phép", "lái", "xe", "ông", "bà", "anh", "chị",
    "em", "cháu", "các", "của", "cho", "với", "là", "được", "đã", "theo", "về", "trong", "ngoài", "sau", "khi",
    "này", "đó", "vì", "để", "những", "một", "hai", "xét", "xử", "sơ", "thụ", "lý", "quyết", "định", "đưa", "ra",
    "hoãn", "đối", "hình", "trực", "tuyến", "điểm", "cầu", "trụ", "sở", "khu", "vực", "gồm", "cơ", "đường", "ngõ",
    "ngách", "hẻm", "bản", "làng", "doanh", "ty", "trách", "nhiệm", "hữu", "hạn", "cổ", "phần", "mặt", "vắng",
    "đơn", "xin", "quê", "quán",
];

/// Cụm nhãn cố định (chữ thường, nguyên dấu): chữ viết hoa đầu cụm được giữ.
const FIELD_PHRASES: &[[&str; 2]] = &[
    ["quốc", "tịch"], ["dân", "tộc"], ["tôn", "giáo"], ["thư", "ký"], ["đại", "diện"], ["nghề", "nghiệp"],
    ["trình", "độ"], ["giới", "tính"], ["tên", "gọi"], ["bố", "đẻ"], ["mẹ", "đẻ"], ["tiền", "án"], ["thẩm", "phán"],
    ["hội", "thẩm"], ["kiểm", "sát"], ["bị", "cáo"], ["bị", "hại"], ["bị", "can"], ["nơi", "sinh"], ["nơi", "cư"],
    ["nơi", "đăng"], ["nơi", "ở"], ["số", "giam"], ["tòa", "án"], ["toà", "án"], ["viện", "kiểm"], ["người", "có"],
    ["người", "bị"], ["người", "làm"], ["người", "đại"], ["luật", "sư"], ["chỗ", "ở"], ["địa", "chỉ"],
    ["căn", "cước"], ["chứng", "minh"], ["ngày", "sinh"], ["vợ", "con"], ["các", "bị"], ["các", "hội"],
    ["nhân", "danh"], ["bản", "án"], ["điều", "tra"], ["công", "ty"], ["doanh", "nghiệp"], ["họ", "tên"],
    ["họ", "và"], ["quê", "quán"], ["cư", "trú"], ["hộ", "chiếu"], ["sinh", "năm"], ["sinh", "ngày"],
];

/// Chữ viết hoa luôn được giữ: kính ngữ và từ không thể là tên.
const SAFE_CAPITALS: &[&str] = &["ông", "bà", "không", "các", "chưa"];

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

/// Token kèm dấu ngăn cách đứng trước nó.
struct Tok {
    text: String,
    lower: String,
    /// Chỉ có dấu cách (không dấu câu) giữa token này và token trước.
    after_space: bool,
}

fn mask_line(words: &[&str]) -> String {
    mask_words(words).join(" ")
}

/// Từng từ của một dòng, đã che chữ. Xét cả dòng vì cụm nhãn cố định nối hai từ.
pub fn mask_words(words: &[&str]) -> Vec<String> {
    let mut toks: Vec<Tok> = Vec::new();
    let mut shapes: Vec<Vec<Part>> = Vec::new();
    for (wi, w) in words.iter().enumerate() {
        let parts = split(w);
        let mut sep_only_space = wi > 0;
        for part in &parts {
            match &part.token {
                Some(t) => {
                    toks.push(Tok { text: t.clone(), lower: t.to_lowercase(), after_space: sep_only_space });
                    sep_only_space = false;
                }
                None => sep_only_space = false,
            }
        }
        shapes.push(parts);
    }

    let mut index = 0;
    let mut out = Vec::new();
    for (w, parts) in words.iter().zip(shapes) {
        // Từ có chữ số hoặc "@" (số giấy tờ, ngày tháng, email): che cả từ.
        let opaque = w.contains('@') || w.chars().any(|c| c.is_numeric());
        let mut s = String::new();
        for part in parts {
            match part.token {
                None => s.push_str(&part.text),
                Some(_) => {
                    let keep = !opaque && keep_token(&toks, index);
                    let hidden = if w.chars().any(|c| c.is_numeric()) && !w.contains('@') { "#" } else { "X" };
                    s.push_str(if keep { &toks[index].text } else { hidden });
                    index += 1;
                }
            }
        }
        out.push(s);
    }
    out
}

fn keep_token(toks: &[Tok], i: usize) -> bool {
    let t = &toks[i];
    let capital = t.text.chars().next().is_some_and(char::is_uppercase);
    if !capital {
        return COMMON.contains(&t.lower.as_str());
    }
    SAFE_CAPITALS.contains(&t.lower.as_str())
        || toks
            .get(i + 1)
            .is_some_and(|n| n.after_space && FIELD_PHRASES.iter().any(|[a, b]| t.lower == *a && n.lower == *b))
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

#[cfg(test)]
mod tests {
    use super::mask_line;

    fn masked(line: &str) -> String {
        mask_line(&line.split(' ').collect::<Vec<_>>())
    }

    fn assert_hidden(line: &str, secrets: &[&str]) {
        let out = masked(line);
        for s in secrets {
            assert!(!out.contains(s), "lộ {s:?} trong {out:?}");
        }
    }

    #[test]
    fn names_that_fold_into_a_field_phrase_stay_hidden() {
        assert_hidden("Nguyễn Thị Trinh, Đỗ Văn Hùng", &["Trinh", "Đỗ", "Hùng"]);
        assert_hidden("Hồ Văn Trọng, ngày 5", &["Hồ", "Trọng"]);
        assert_hidden("bị cáo Tiến, An", &["Tiến", "An"]);
        assert_hidden("Nguyễn Thị Thắm, Phan Văn Nam", &["Thắm", "Phan", "Nam"]);
    }

    #[test]
    fn lowercase_words_near_common_words_and_emails_stay_hidden() {
        assert_hidden("liên hệ thanh.hung@gmail.com hoặc tâm", &["thanh", "hung", "gmail", "tâm"]);
    }

    #[test]
    fn numbers_and_place_names_are_hidden_but_field_phrases_stay_visible() {
        let out = masked("Quốc tịch: Việt Nam; Nơi cư trú: thôn Phúc Hòa, xã Gia Lâm; sinh năm 1986");
        assert!(out.starts_with("Quốc tịch: X X; Nơi cư trú: thôn X X, xã X X; sinh năm #"), "{out}");
    }
}
