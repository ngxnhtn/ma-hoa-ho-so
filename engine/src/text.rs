//! Văn bản OCR của một Tài liệu: các từ kèm vị trí trên trang.

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

/// Hình chữ nhật tính bằng điểm PDF (1/72 inch), gốc ở góc trên-trái trang.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    /// Hình chữ nhật nhỏ nhất chứa cả hai.
    pub fn union(&self, other: &Rect) -> Rect {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Rect { x, y, width: self.right().max(other.right()) - x, height: self.bottom().max(other.bottom()) - y }
    }

    /// Đổi đơn vị: nhân mọi toạ độ với `factor` (ví dụ điểm → pixel).
    pub fn scaled(&self, factor: f32) -> Rect {
        Rect { x: self.x * factor, y: self.y * factor, width: self.width * factor, height: self.height * factor }
    }

    /// Nới đều bốn phía thêm `by`, không vượt khỏi trang `page_width`×`page_height`.
    pub fn inflated(&self, by: f32, page_width: f32, page_height: f32) -> Rect {
        let (x, y) = ((self.x - by).max(0.0), (self.y - by).max(0.0));
        Rect { x, y, width: (self.right() + by).min(page_width) - x, height: (self.bottom() + by).min(page_height) - y }
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.right() && other.x < self.right() && self.y < other.bottom() && other.y < self.bottom()
    }
}

/// Phần lõi theo chiều dọc của khung từ OCR, để Vùng che của dòng kề không
/// "chạm" nhầm vào từ.
pub(crate) fn word_core(r: &Rect) -> Rect {
    Rect { y: r.y + r.height * 0.15, height: r.height * 0.7, ..*r }
}

/// Một từ OCR đọc được.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub text: String,
    pub bbox: Rect,
    /// Độ tin cậy OCR, 0–100.
    pub confidence: f32,
    /// Số thứ tự dòng trên trang, theo thứ tự đọc.
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageText {
    pub width_pt: f32,
    pub height_pt: f32,
    /// Theo thứ tự đọc.
    pub words: Vec<Word>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DocumentText {
    pub pages: Vec<PageText>,
}

impl DocumentText {
    pub fn word(&self, page: usize, word: usize) -> Option<&Word> {
        self.pages.get(page)?.words.get(word)
    }

    /// Đưa chữ của mọi từ về dạng NFC: chỉ số ký tự của Lần nhắc tính trên dạng này,
    /// bất kể engine OCR trả về NFC hay NFD.
    pub fn normalized(mut self) -> Self {
        for w in self.pages.iter_mut().flat_map(|p| p.words.iter_mut()) {
            w.text = w.text.nfc().collect();
        }
        self
    }
}
