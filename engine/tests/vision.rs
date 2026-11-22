//! OCR bằng Apple Vision (chỉ có trên macOS).

#![cfg(target_os = "macos")]

mod common;

use common::*;
use engine::{AppleVision, OcrEngine};

/// Khung từ của Vision không ôm khít nét chữ (Apple ghi rõ như vậy): nó trùm
/// kín chữ và thừa ra tới vài điểm, nhiều nhất ở phía dưới (theo chiều cao
/// dòng). Che rộng hơn chữ một chút thì an toàn; chỉ cần không lấn sang chữ bên
/// cạnh (ảnh test: chữ 14pt, khoảng trắng giữa hai từ ~4pt).
const MAX_MARGIN_PT: f32 = 4.0;

#[test]
fn apple_vision_reads_vietnamese_words_with_boxes_that_cover_each_word_in_points() {
    let fx = text_image(&["Bị cáo Nguyễn Văn Thành", "sinh năm 1986, trú tại Hà Nội"]);

    let words = AppleVision::new(false).expect("máy hỗ trợ tiếng Việt").recognize(&fx.image, TEXT_DPI).unwrap();

    let read: Vec<_> = words.iter().map(|w| (w.text.as_str(), w.line)).collect();
    let drawn: Vec<_> = fx.words.iter().map(|w| (w.text.as_str(), w.line)).collect();
    assert_eq!(read, drawn);
    for (w, d) in words.iter().zip(&fx.words) {
        let (a, b) = (&w.bbox, &d.ink);
        let margins = [b.x - a.x, b.y - a.y, a.right() - b.right(), a.bottom() - b.bottom()];
        assert!(
            margins.iter().all(|&m| (-0.5..=MAX_MARGIN_PT).contains(&m)),
            "{}: khung OCR {a:?} phải trùm nét vẽ {b:?} (lề trái, trên, phải, dưới: {margins:?})",
            w.text
        );
        assert!(w.confidence > 50.0, "{}: {}", w.text, w.confidence);
    }
}
