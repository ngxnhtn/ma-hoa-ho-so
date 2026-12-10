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

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    /// Phần chung của hai hình chữ nhật, nếu có.
    pub fn intersection(&self, other: &Rect) -> Option<Rect> {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        let (right, bottom) = (self.right().min(other.right()), self.bottom().min(other.bottom()));
        (right > x && bottom > y).then_some(Rect { x, y, width: right - x, height: bottom - y })
    }

    /// Phần của hình này nằm dưới `other`, theo diện tích (0 tới 1).
    pub fn share_covered_by(&self, other: &Rect) -> f32 {
        let area = self.width * self.height;
        match self.intersection(other) {
            Some(c) if area > 0.0 => c.width * c.height / area,
            _ => 0.0,
        }
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.right() && other.x < self.right() && self.y < other.bottom() && other.y < self.bottom()
    }
}

/// Dạng so khớp không dấu: chữ thường, bỏ dấu thanh và dấu mũ, đ → d. Dùng
/// chung cho tìm kiếm bỏ qua dấu, nhận diện tự động và mọi chỗ cần so "bỏ dấu".
pub fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'đ' { 'd' } else { c })
        .nfc()
        .collect()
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

/// Vị trí trong thứ tự đọc của một chỗ `r` trên trang: chỉ số của từ OCR đầu
/// tiên nằm dưới, hoặc sau, chỗ đó (từ cùng dòng ở bên phải, hoặc dòng dưới).
pub(crate) fn reading_index(words: &[Word], r: &Rect) -> usize {
    words
        .iter()
        .position(|w| {
            let center_y = w.bbox.y + w.bbox.height / 2.0;
            let same_line = center_y >= r.y && center_y < r.bottom();
            center_y >= r.bottom() || (same_line && w.bbox.right() > r.x)
        })
        .unwrap_or(words.len())
}

impl Word {
    /// Từ nằm dưới Vùng che `r`. Chỉ xét phần lõi theo chiều dọc của khung
    /// từ, để Vùng che của dòng kề chạm nhẹ không tính.
    pub fn is_under(&self, r: &Rect) -> bool {
        let b = &self.bbox;
        Rect { y: b.y + b.height * 0.15, height: b.height * 0.7, ..*b }.intersects(r)
    }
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
