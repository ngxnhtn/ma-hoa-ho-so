mod common;

use common::*;

/// PDFium chỉ nạp được một lần mỗi tiến trình; Engine tạo sau (test chạy song
/// song, CLI, app) vẫn phải dùng được.
#[test]
fn a_second_engine_in_the_same_process_still_works() {
    let first = engine();
    let second = engine();

    assert_eq!(load(&second, &mrc_pdf(2)).pages().len(), 2);
    assert_eq!(load(&first, &mrc_pdf(1)).pages().len(), 1);
}

#[test]
fn page_info_reports_size_in_points_and_native_scan_resolution() {
    let engine = engine();
    let pages = load(&engine, &mrc_pdf(2)).pages().to_vec();

    assert_eq!(pages.len(), 2);
    assert!((pages[0].width_pt - PAGE_W_PT).abs() < 0.01);
    assert!((pages[0].height_pt - PAGE_H_PT).abs() < 0.01);
    // 834px trên 200pt = 300.24dpi
    assert!((pages[0].native_dpi - 300.0).abs() < 1.0, "{}", pages[0].native_dpi);
}

#[test]
fn rendered_page_includes_the_text_mask_layer_over_the_background() {
    let engine = engine();
    let img = engine.render_page(&load(&engine, &mrc_pdf(1)), 0, 150.0).unwrap();

    // 200pt ở 150dpi = 416.7px
    assert!((img.width() as i32 - 417).abs() <= 1, "{}", img.width());
    assert!(mean_luma(&img, 150.0, INK) < 30.0, "lớp mask chữ bị thiếu");
    assert!(mean_luma(&img, 150.0, BLANK) > 230.0);
}

#[test]
fn rendered_page_shows_annotations_as_they_appear_on_screen() {
    let engine = engine();
    let img = engine.render_page(&load(&engine, &mrc_pdf(1)), 0, 150.0).unwrap();

    // Thứ hiện trên màn hình Duyệt phải giống thứ được xuất ra.
    assert!(mean_luma(&img, 150.0, STAMP) < 30.0, "annotation bị bỏ khi dựng trang");
}

#[test]
fn a_page_rendered_for_display_is_a_jpeg_of_the_size_for_its_resolution() {
    let engine = engine();
    let doc = load(&engine, &mrc_pdf(1));

    let jpeg = engine.render_page_jpeg(&doc, 0, 144.0).unwrap();

    let img = image::load_from_memory_with_format(&jpeg, image::ImageFormat::Jpeg).expect("là ảnh JPEG");
    assert_eq!((img.width(), img.height()), (400, 200), "trang 200×100pt ở 144 dpi");
}
