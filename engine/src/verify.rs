//! Kiểm tra rò rỉ trên Bản đã che: tìm giá trị gốc của các Thực thể bị che
//! trong lớp chữ (thứ copy được) và trên ảnh trang (OCR lại).

use std::sync::atomic::AtomicBool;

use serde::Serialize;
use unicode_normalization::UnicodeNormalization;

use crate::{Document, DocumentText, Engine, OcrEngine, PageText, Rect, Result, SearchOptions, Word, search};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum LeakPlace {
    /// Lớp chữ ẩn: copy hoặc tìm kiếm trong trình đọc PDF là thấy.
    TextLayer,
    /// Ảnh trang: nhìn là thấy (OCR lại đọc được).
    Image,
}

/// Một chỗ giá trị gốc còn lộ trong Bản đã che.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Leak {
    pub value: String,
    pub page: usize,
    /// Chữ tìm thấy (có thể khác giá trị gốc vì lỗi OCR hoặc mất dấu).
    pub found: String,
    pub place: LeakPlace,
}

impl Engine {
    /// Tìm mọi chỗ còn lộ `values` trong Bản đã che. Giá trị có từ hai chữ
    /// (có chữ cái) trở lên: tìm bỏ qua dấu và chịu lỗi OCR. Giá trị khác (một
    /// chữ, số, ngày tháng): khớp đúng cả dấu và hoa/thường, tránh báo nhầm
    /// ("An" không khớp "an", "ăn"; "12/03/1990" không khớp "12/03/1991").
    pub fn find_leaks(&self, redacted: &Document, values: &[String], ocr: &dyn OcrEngine) -> Result<Vec<Leak>> {
        let layer = DocumentText {
            pages: (0..redacted.pages().len())
                .map(|i| Ok(text_layer_page(&self.page_text(redacted, i)?)))
                .collect::<Result<_>>()?,
        }
        .normalized();
        let image = self.ocr_document(redacted, ocr, &|_, _| {}, &AtomicBool::new(false))?.normalized();

        let mut leaks = Vec::new();
        for value in values {
            let fuzzy = is_phrase(value);
            let opts = if fuzzy { SearchOptions { ignore_diacritics: true, ocr_tolerant: true } } else { SearchOptions::default() };
            for (place, doc) in [(LeakPlace::TextLayer, &layer), (LeakPlace::Image, &image)] {
                for m in search(doc, value, opts) {
                    // Khớp đúng thì phân biệt cả hoa/thường: "An" không phải "an".
                    let leaked =
                        if fuzzy { !last_word_became_its_letter(&m.text, value) } else { tokens(&m.text) == tokens(value) };
                    if leaked {
                        leaks.push(Leak { value: value.clone(), page: m.first_page(), found: m.text, place });
                    }
                }
            }
        }
        Ok(leaks)
    }
}

/// Chỗ khớp gần đúng mà từ cuối của giá trị đã thành Tên nhãn chữ cái: từ cuối
/// là chữ cái đầu của chính từ đó, có thể kèm số. Đó là Tên nhãn của Che Tên
/// gọi ("Nguyễn Văn A1" với "Nguyễn Văn An") hay của Tổ chức có tên một chữ
/// ("Công ty TNHH H" với "Công ty TNHH Hà"), không phải Rò rỉ. Chữ cái ở chỗ khác
/// (OCR đọc "Lê" thành "L" trong "L Văn An") vẫn là Rò rỉ.
fn last_word_became_its_letter(found: &str, value: &str) -> bool {
    let (found, value) = (tokens(found), tokens(value));
    let (Some(label), Some(word)) = (found.last(), value.last()) else { return false };
    let Some(letter) = crate::case::given_name::initial(word) else { return false };
    found.len() == value.len()
        && label != word
        && label.strip_prefix(letter.as_str()).is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()))
}

/// Có ít nhất hai từ chứa chữ cái (tên, địa chỉ), khác với một chữ hay số.
fn is_phrase(value: &str) -> bool {
    tokens(value).iter().filter(|t| t.chars().any(char::is_alphabetic)).count() >= 2
}

fn tokens(s: &str) -> Vec<String> {
    s.nfc().collect::<String>().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// Chữ của lớp chữ thành các từ (vị trí không cần, chỉ thứ tự và dòng).
fn text_layer_page(text: &str) -> PageText {
    let mut words = Vec::new();
    for (line, l) in text.lines().enumerate() {
        for (i, w) in l.split_whitespace().enumerate() {
            let bbox = Rect { x: i as f32, y: line as f32, width: 1.0, height: 1.0 };
            words.push(Word { text: w.to_string(), bbox, confidence: 100.0, line: line as u32 });
        }
    }
    PageText { width_pt: 0.0, height_pt: 0.0, words }
}
