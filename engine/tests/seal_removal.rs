//! Vùng che Con dấu, chữ ký tẩy mực đỏ thành màu giấy, chữ đen bên dưới vẫn
//! đọc được, không in nhãn; lớp chữ ẩn bỏ chữ OCR của chính con dấu.

mod common;

use common::*;
use engine::{ColorMode, DocumentText, ExportOptions, LabeledRegion, PageText, RedactionPlan, RedactionRegion, Rect, Word};
use image::{Rgb, RgbImage};

const DPI: f32 = 300.0;
/// Giấy ngà nhạt, khác trắng thuần để thấy màu giấy ước lượng tại chỗ.
const PAPER: Rgb<u8> = Rgb([232, 224, 205]);
const RED_INK: Rgb<u8> = Rgb([205, 45, 55]);
const PINK_EDGE: Rgb<u8> = Rgb([240, 200, 202]);
const BLACK_INK: Rgb<u8> = Rgb([25, 25, 25]);

type AreaPx = (u32, u32, u32, u32);

fn to_pt(r: AreaPx) -> Rect {
    let s = 72.0 / DPI;
    Rect { x: r.0 as f32 * s, y: r.1 as f32 * s, width: r.2 as f32 * s, height: r.3 as f32 * s }
}

fn paint(img: &mut RgbImage, (x, y, w, h): AreaPx, color: Rgb<u8>) {
    for yy in y..y + h {
        for xx in x..x + w {
            img.put_pixel(xx, yy, color);
        }
    }
}

fn seal_plan(r: AreaPx, text: Option<DocumentText>) -> RedactionPlan {
    let region = RedactionRegion { page: 0, rect: to_pt(r) };
    let seal = LabeledRegion::new(region, Some(engine::SEAL_LABEL.into()), None);
    RedactionPlan { regions: vec![seal], text }
}

fn pixel(img: &RgbImage, x: u32, y: u32) -> [u8; 3] {
    img.get_pixel(x, y).0
}

fn luma([r, g, b]: [u8; 3]) -> f32 {
    (f32::from(r) * 299.0 + f32::from(g) * 587.0 + f32::from(b) * 114.0) / 1000.0
}

fn near_color(got: [u8; 3], want: [u8; 3], tolerance: i32) -> bool {
    got.iter().zip(want).all(|(&g, w)| (i32::from(g) - i32::from(w)).abs() <= tolerance)
}

#[test]
fn red_ink_inside_a_seal_region_becomes_the_paper_color_and_black_text_stays() {
    let eng = engine();
    let mut img = RgbImage::from_pixel(420, 300, PAPER);
    // Chữ đen "văn bản" nằm dưới con dấu.
    paint(&mut img, (70, 160, 180, 22), BLACK_INK);
    // Mực đỏ của con dấu trên giấy, đè lên một phần chữ đen, và viền hồng nhạt.
    paint(&mut img, (80, 70, 110, 34), RED_INK);
    paint(&mut img, (110, 158, 40, 26), RED_INK);
    paint(&mut img, (220, 70, 40, 20), PINK_EDGE);
    // Chữ đỏ khác ngoài Vùng che: phải còn nguyên.
    paint(&mut img, (360, 40, 40, 24), RED_INK);
    let pdf = image_pdf(&img, DPI);

    // Vùng che bao con dấu và phần chữ đen bị đè, không bao chữ đỏ ngoài.
    let plan = seal_plan((50, 40, 240, 190), None);
    let out = eng
        .redact_with_options(&load(&eng, &pdf), &plan, &ExportOptions { jpeg_quality: 95, ..Default::default() }, &|_, _| {})
        .unwrap();
    let page = eng.render_page(&load(&eng, &out), 0, DPI).unwrap();

    // Mực đỏ trên giấy (và cả viền hồng chuyển sắc) thành đúng màu giấy, không phải trắng thuần.
    assert!(near_color(pixel(&page, 120, 85), PAPER.0, 12), "{:?}", pixel(&page, 120, 85));
    assert!(near_color(pixel(&page, 240, 80), PAPER.0, 12), "{:?}", pixel(&page, 240, 80));
    // Chữ đen dưới vùng dấu vẫn đen, không bị tô ô hay lem.
    assert!(luma(pixel(&page, 80, 170)) < 60.0, "{:?}", pixel(&page, 80, 170));
    // Mực đỏ ngoài Vùng che không bị đụng tới.
    let outside = pixel(&page, 380, 52);
    assert!(outside[0] > outside[1] + 80 && outside[0] > outside[2] + 80, "{outside:?}");
}

#[test]
fn a_seal_region_prints_no_label_and_no_solid_box() {
    let eng = engine();
    // Giấy trắng ngà, không có mực đỏ: Vùng con dấu không được tô gì, không in chữ.
    let img = RgbImage::from_pixel(300, 180, PAPER);
    let pdf = image_pdf(&img, DPI);
    let plan = seal_plan((30, 30, 220, 110), None);
    let out = eng
        .redact_with_options(&load(&eng, &pdf), &plan, &ExportOptions { jpeg_quality: 95, ..Default::default() }, &|_, _| {})
        .unwrap();
    let page = eng.render_page(&load(&eng, &out), 0, DPI).unwrap();

    let darkest = (35..135)
        .flat_map(|y| (35..245).map(move |x| (x, y)))
        .map(|(x, y)| luma(pixel(&page, x, y)))
        .fold(f32::MAX, f32::min);
    assert!(darkest > 180.0, "không có ô đen hay chữ nhãn trong vùng dấu: tối nhất {darkest}");
}

#[test]
fn red_ink_is_erased_in_every_color_mode() {
    for color in [ColorMode::Color, ColorMode::Gray, ColorMode::BlackWhite] {
        let eng = engine();
        let mut img = RgbImage::from_pixel(240, 160, Rgb([255, 255, 255]));
        paint(&mut img, (60, 50, 100, 50), RED_INK);
        let pdf = image_pdf(&img, DPI);
        let plan = seal_plan((40, 30, 140, 90), None);
        let options = ExportOptions { color, jpeg_quality: 95, ..Default::default() };
        let out = eng.redact_with_options(&load(&eng, &pdf), &plan, &options, &|_, _| {}).unwrap();
        let page = eng.render_page(&load(&eng, &out), 0, DPI).unwrap();

        // Trước đây mực đỏ thành xám đậm/đen ở chế độ Xám và Đen trắng; giờ là nền sáng.
        let center = pixel(&page, 110, 75);
        assert!(luma(center) > 200.0, "{color:?}: {center:?}");
    }
}

#[test]
fn words_on_the_seals_own_red_ink_are_dropped_but_black_words_under_it_stay_in_the_text_layer() {
    let eng = engine();
    let (page_w_px, page_h_px) = (600u32, 300u32);
    let mut img = RgbImage::from_pixel(page_w_px, page_h_px, PAPER);
    // Chữ đỏ của con dấu, chữ đen của Tài liệu bên dưới bị dấu đè một nét đỏ,
    // và chữ đỏ khác ngoài Vùng che.
    let stamp_box: AreaPx = (50, 40, 110, 30);
    let body_box: AreaPx = (50, 150, 130, 28);
    let heading_box: AreaPx = (420, 40, 120, 30);
    paint(&mut img, stamp_box, RED_INK);
    // Chữ đen thưa nét như chữ in thật, bị một dải mực đỏ đè ngang: mực đỏ
    // nhiều pixel hơn mực đen nhưng chữ đen vẫn còn nét nên từ phải được giữ.
    for x in [50, 76, 102, 128, 154] {
        paint(&mut img, (x, body_box.1, 12, body_box.3), BLACK_INK);
    }
    paint(&mut img, (50, 156, 130, 16), RED_INK);
    paint(&mut img, heading_box, RED_INK);
    let pdf = image_pdf(&img, DPI);

    let word = |text: &str, b: AreaPx, line| Word { text: text.into(), bbox: to_pt(b), confidence: 90.0, line };
    let text = DocumentText {
        pages: vec![PageText {
            width_pt: page_w_px as f32 * 72.0 / DPI,
            height_pt: page_h_px as f32 * 72.0 / DPI,
            words: vec![
                word("DAU", stamp_box, 0),
                word("NOIDUNG", body_box, 1),
                word("TIEUDE", heading_box, 0),
            ],
        }],
    };
    // Vùng che chỉ bao con dấu và chữ đen bên dưới, không bao tiêu đề đỏ ngoài.
    let plan = seal_plan((30, 20, 180, 190), Some(text));
    let out = eng.redact(&load(&eng, &pdf), &plan).unwrap();

    let copied = eng.page_text(&load(&eng, &out), 0).unwrap();
    assert!(copied.contains("NOIDUNG"), "chữ đen dưới dấu còn trong lớp chữ: {copied:?}");
    assert!(copied.contains("TIEUDE"), "chữ đỏ ngoài vùng dấu còn trong lớp chữ: {copied:?}");
    assert!(!copied.contains("DAU"), "chữ OCR của chính con dấu bị bỏ: {copied:?}");
}

#[test]
fn red_ink_outside_the_seal_region_does_not_drop_a_black_word_at_its_edge() {
    let eng = engine();
    let (page_w_px, page_h_px) = (500u32, 220u32);
    let mut img = RgbImage::from_pixel(page_w_px, page_h_px, PAPER);
    // Từ chữ đen nằm gần mép Vùng che; phần lớn mực đỏ nằm ngoài Vùng che.
    let word_box: AreaPx = (120, 80, 100, 30);
    for x in [120, 145, 170, 195] {
        paint(&mut img, (x, 80, 12, 30), BLACK_INK);
    }
    paint(&mut img, (180, 80, 120, 30), RED_INK);
    let pdf = image_pdf(&img, DPI);

    let text = DocumentText {
        pages: vec![PageText {
            width_pt: page_w_px as f32 * 72.0 / DPI,
            height_pt: page_h_px as f32 * 72.0 / DPI,
            words: vec![Word { text: "CHUDEN".into(), bbox: to_pt(word_box), confidence: 90.0, line: 0 }],
        }],
    };
    // Vùng che chỉ tới x=170px, không bao phần mực đỏ từ x=180 trở đi.
    let plan = seal_plan((80, 60, 90, 70), Some(text));
    let out = eng.redact(&load(&eng, &pdf), &plan).unwrap();

    let copied = eng.page_text(&load(&eng, &out), 0).unwrap();
    assert!(copied.contains("CHUDEN"), "mực đỏ ngoài Vùng che không được làm từ chữ đen bị bỏ: {copied:?}");
}
