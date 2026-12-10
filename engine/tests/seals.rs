//! Tìm con dấu đỏ trên ảnh trang: ảnh tổng hợp ở 100 dpi, khổ A4.

mod common;

use common::drawing::*;
use engine::{Rect, find_seals};
use image::RgbImage;

/// Điểm (pt) ra xăng-ti-mét.
fn cm(pt: f32) -> f32 {
    pt / 72.0 * 2.54
}

fn in_cm(r: &Rect) -> (f32, f32, f32, f32) {
    (cm(r.x), cm(r.y), cm(r.width), cm(r.height))
}

fn found(img: &RgbImage) -> Vec<(f32, f32, f32, f32)> {
    find_seals(img, DRAW_DPI).iter().map(in_cm).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.3
}

#[test]
fn a_round_seal_is_covered_with_a_small_margin() {
    let mut img = page();
    round_seal(&mut img, (14.0, 24.0), 4.0, RED);

    let f = found(&img);

    assert_eq!(f.len(), 1, "{f:?}");
    let (x, y, w, h) = f[0];
    // Vệt đỏ rộng 4 cm, thêm lề khoảng 10% mỗi bên.
    assert!(near(w, 4.8) && near(h, 4.8), "{f:?}");
    assert!(near(x, 11.6) && near(y, 21.6), "{f:?}");
}

#[test]
fn oval_and_faded_seals_are_found() {
    let mut img = page();
    ring(&mut img, (6.0, 8.0), (2.2, 1.7), 0.1, RED);
    round_seal(&mut img, (15.0, 20.0), 3.6, FADED_RED);

    assert_eq!(found(&img).len(), 2, "{:?}", found(&img));
}

#[test]
fn half_a_seal_at_the_page_edge_is_a_seal() {
    // Dấu giáp lai: chỉ còn nửa vòng bên trái ở mép phải trang.
    let mut img = page();
    round_seal(&mut img, (21.0, 12.0), 4.0, RED);

    let f = found(&img);

    assert_eq!(f.len(), 1, "{f:?}");
    let (x, _, w, h) = f[0];
    assert!(near(x + w, 21.0) && near(h, 4.8), "chạm mép phải, cao cả con dấu: {f:?}");
}

#[test]
fn a_name_or_title_stamp_is_covered_on_its_own() {
    let mut img = page();
    round_seal(&mut img, (13.0, 23.0), 4.0, RED);
    // Dấu tên dưới chữ ký: "NGUYỄN VĂN AN" đỏ, dài 5 cm, cao 0,8 cm.
    text_line(&mut img, (12.0, 26.5), (5.0, 0.8), RED);

    let f = found(&img);

    assert_eq!(f.len(), 2, "{f:?}");
    assert!(f.iter().any(|&(_, y, w, h)| y > 26.0 && near(w, 6.0) && h < 1.5), "{f:?}");
}

#[test]
fn red_headings_underlines_and_scribbles_are_not_seals() {
    let mut img = page();
    text_line(&mut img, (3.0, 3.0), (15.0, 0.7), RED);
    bar(&mut img, (4.0, 6.0), (6.0, 0.06), RED);
    // Nét nguệch ngoạc đỏ cỡ một con dấu, không có vòng.
    for k in 0..400 {
        let t = k as f32 / 400.0;
        let x = 5.0 + 4.0 * t;
        let y = 12.0 + 2.0 * (t * 18.0).sin();
        bar(&mut img, (x, y), (0.06, 0.06), RED);
    }

    assert_eq!(found(&img), []);
}

#[test]
fn rings_in_black_blue_or_gray_are_not_red_seals() {
    let mut img = page();
    round_seal(&mut img, (5.0, 6.0), 4.0, BLACK);
    round_seal(&mut img, (14.0, 6.0), 4.0, BLUE);
    round_seal(&mut img, (9.0, 18.0), 4.0, GRAY);

    assert_eq!(found(&img), []);
}

#[test]
fn a_small_round_stamp_in_the_corner_is_a_seal() {
    let mut img = page();
    ring(&mut img, (19.4, 1.4), (1.0, 1.0), 0.08, RED);
    text_line(&mut img, (18.9, 1.2), (1.0, 0.3), RED);

    let f = found(&img);

    assert_eq!(f.len(), 1, "{f:?}");
    assert!(near(f[0].2, 2.4), "{f:?}");
}

#[test]
fn a_large_framed_stamp_is_a_seal() {
    // Dấu "Đến": khung chữ nhật đỏ 6 × 2,5 cm, chữ bên trong.
    let mut img = page();
    let (x, y, w, h) = (1.0, 4.5, 6.0, 2.5);
    bar(&mut img, (x, y), (w, 0.08), RED);
    bar(&mut img, (x, y + h - 0.08), (w, 0.08), RED);
    bar(&mut img, (x, y), (0.08, h), RED);
    bar(&mut img, (x + w - 0.08, y), (0.08, h), RED);
    text_line(&mut img, (x + 0.5, y + 0.5), (4.0, 0.5), RED);
    text_line(&mut img, (x + 0.5, y + 1.4), (3.0, 0.5), RED);

    let f = found(&img);

    assert_eq!(f.len(), 1, "{f:?}");
    assert!(near(f[0].2, 7.2) && near(f[0].3, 3.0), "{f:?}");
}

#[test]
fn the_pieces_of_a_cross_page_seal_along_the_margin_are_covered_together() {
    // Dấu giáp lai: chỉ còn vài mẩu hẹp ở lề phải, mép giấy không trùng mép ảnh.
    let mut img = page();
    bar(&mut img, (20.1, 10.5), (0.5, 1.5), RED);
    bar(&mut img, (20.2, 12.9), (0.4, 1.0), RED);
    bar(&mut img, (20.3, 14.4), (0.3, 0.5), RED);

    let f = found(&img);

    assert_eq!(f.len(), 1, "{f:?}");
    let (_, y, _, h) = f[0];
    assert!(y < 10.5 && y + h > 14.9, "phủ cả ba mẩu: {f:?}");
}

#[test]
fn a_seal_crossed_by_a_signature_in_blue_ink_is_found() {
    let mut img = page();
    round_seal(&mut img, (11.0, 18.0), 3.4, RED);
    // Chữ ký mực xanh đè ngang con dấu, che mất gần nửa vòng.
    for k in 0..600 {
        let t = k as f32 / 600.0;
        bar(&mut img, (9.0 + 5.0 * t, 17.0 + 1.2 * (t * 9.0).sin()), (0.25, 0.9), BLUE);
    }

    assert_eq!(found(&img).len(), 1, "{:?}", found(&img));
}

#[test]
fn pieces_in_the_left_margin_are_grouped_but_far_apart_pieces_and_specks_are_not() {
    let mut img = page();
    // Hai mẩu giáp lai lề trái gần nhau, một mẩu xa hơn 3 cm, một chấm bẩn.
    bar(&mut img, (0.2, 8.0), (0.5, 1.2), RED);
    bar(&mut img, (0.3, 10.0), (0.4, 0.8), RED);
    bar(&mut img, (0.3, 16.0), (0.5, 1.0), RED);
    bar(&mut img, (0.5, 25.0), (0.15, 0.15), RED);

    let f = found(&img);

    assert_eq!(f.len(), 2, "{f:?}");
    assert!(f[0].1 < 8.0 && f[0].1 + f[0].3 > 10.8, "hai mẩu gần nhau chung một Vùng che: {f:?}");
}

#[test]
fn a_long_line_of_red_marks_down_the_margin_is_not_one_region() {
    // Ghi chú đỏ dọc lề, cách nhau 2 cm suốt trang: không gom thành một Vùng che dài cả lề.
    let mut img = page();
    let mut y = 2.0;
    while y < 27.0 {
        bar(&mut img, (20.2, y), (0.5, 0.5), RED);
        y += 2.0;
    }

    let f = found(&img);

    assert!(f.iter().all(|&(_, _, _, h)| h < 7.0), "{f:?}");
}

#[test]
fn a_name_stamp_next_to_a_seal_gets_its_own_region() {
    let mut img = page();
    round_seal(&mut img, (13.0, 23.0), 4.0, RED);
    // Dấu tên dưới con dấu 0,6 cm: phần nới của hai Vùng che chồng lên nhau. (Sát
    // hơn 0,3 cm thì nét hai dấu gom thành một vệt, một Vùng che phủ cả hai.)
    text_line(&mut img, (11.0, 25.6), (5.0, 0.8), RED);

    assert_eq!(found(&img).len(), 2, "{:?}", found(&img));
}
