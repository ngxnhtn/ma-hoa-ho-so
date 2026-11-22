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

fn vision() -> AppleVision {
    AppleVision::new().expect("Vision trên máy này đọc được tiếng Việt")
}

#[test]
fn apple_vision_reads_vietnamese_words_with_boxes_that_cover_each_word_in_points() {
    let fx = text_image(&["Bị cáo Nguyễn Văn Thành", "sinh năm 1986, trú tại Hà Nội"]);

    let words = vision().recognize(&fx.image, TEXT_DPI).unwrap();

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

/// Phần đầu bản án chia hai cột (tên Tòa án, số bản án bên trái; quốc hiệu,
/// ngày bên phải) được đọc hết cột trái rồi tới cột phải, rồi mới tới thân bài:
/// tên Tòa án ngắt nhiều dòng vẫn liền nhau để tìm và nhận diện, và thân bài
/// không bị chen vào giữa hai cột. Bố cục như trang A4 thật (toạ độ điểm PDF:
/// trái, đường chân chữ).
#[test]
fn a_two_column_header_is_read_column_by_column_before_the_body() {
    let layout: [(&str, f32, f32); 9] = [
        ("TÒA ÁN NHÂN DÂN", 60.0, 50.0),
        ("CỘNG HÒA XÃ HỘI CHỦ NGHĨA", 300.0, 50.0),
        ("HUYỆN ĐÔNG ANH", 65.0, 69.0),
        ("Độc lập - Tự do - Hạnh phúc", 324.0, 69.0),
        ("TỈNH BẮC GIANG", 67.0, 88.0),
        ("Bản án số: 12/2024/HS-ST", 48.0, 115.0),
        ("Ngày 05 tháng 3 năm 2024", 360.0, 115.0),
        ("Bị cáo Trần Thị Mai, sinh năm 1990, trú tại thôn Hạ, xã Yên,", 48.0, 148.0),
        ("huyện Lạng Giang, tỉnh Bắc Giang.", 48.0, 168.0),
    ];
    let px = |pt: f32| (pt * TEXT_DPI / 72.0) as i64;
    let mut page = image::GrayImage::from_pixel(px(620.0) as u32, px(200.0) as u32, image::Luma([255]));
    for (text, x, baseline) in layout {
        // Mỗi dòng vẽ riêng (chữ bắt đầu ở 36pt, chân chữ ở 40pt) rồi chồng lên trang.
        let line = text_image_wide(&[text], 620.0);
        darken(&mut page, &line.image, px(x - 36.0), px(baseline - 40.0));
    }

    let words = vision().recognize(&page, TEXT_DPI).unwrap();

    let firsts: Vec<&str> = words
        .iter()
        .enumerate()
        .filter(|(i, w)| *i == 0 || words[i - 1].line != w.line)
        .map(|(_, w)| w.text.as_str())
        .collect();
    assert_eq!(firsts, ["TÒA", "HUYỆN", "TỈNH", "Bản", "CỘNG", "Độc", "Ngày", "Bị", "huyện"]);
}

/// Chồng ảnh `top` lên `page` tại (x, y), giữ chỗ tối hơn (nền trắng không xoá chữ đã có).
fn darken(page: &mut image::GrayImage, top: &image::GrayImage, x: i64, y: i64) {
    for (tx, ty, p) in top.enumerate_pixels() {
        let (px, py) = (x + tx as i64, y + ty as i64);
        if (0..page.width() as i64).contains(&px) && (0..page.height() as i64).contains(&py) {
            let q = page.get_pixel_mut(px as u32, py as u32);
            q.0[0] = q.0[0].min(p.0[0]);
        }
    }
}
