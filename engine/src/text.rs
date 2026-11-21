//! Văn bản OCR của một Tài liệu: các từ kèm vị trí trên trang.

use serde::{Deserialize, Serialize};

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

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.right() && other.x < self.right() && self.y < other.bottom() && other.y < self.bottom()
    }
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
