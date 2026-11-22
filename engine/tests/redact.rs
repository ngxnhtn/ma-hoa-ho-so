mod common;

use common::*;
use engine::RedactionRegion;

fn region_over_ink(page: usize) -> RedactionRegion {
    region(page, INK)
}

#[test]
fn pages_and_areas_outside_redaction_regions_keep_their_content() {
    let engine = engine();
    let out = engine.redact(&load(&engine, &mrc_pdf(2)), &plan(&[region_over_ink(1)])).unwrap();

    let page0 = engine.render_page(&load(&engine, &out), 0, 150.0).unwrap();
    let page1 = engine.render_page(&load(&engine, &out), 1, 150.0).unwrap();
    // Trang 1 không có Vùng che: chữ còn nguyên.
    assert!(mean_luma(&page0, 150.0, INK) < 30.0);
    // Phần ngoài Vùng che vẫn là nền giấy.
    assert!(mean_luma(&page1, 150.0, BLANK) > 230.0);
}

#[test]
fn redacted_region_is_filled_even_where_the_source_was_blank() {
    let engine = engine();
    let out = engine.redact(&load(&engine, &mrc_pdf(1)), &plan(&[region(0, BLANK)])).unwrap();

    // Kiểm tra ở độ phân giải gốc: mọi pixel bên trong đều tối, không chỉ trung bình.
    let img = engine.render_page(&load(&engine, &out), 0, 300.0).unwrap();
    assert!(max_luma(&img, 300.0, BLANK) < 40.0, "{}", max_luma(&img, 300.0, BLANK));
}

#[test]
fn redacted_output_is_a_new_pdf_with_one_flattened_image_per_page() {
    let engine = engine();
    let out = engine.redact(&load(&engine, &mrc_pdf(3)), &plan(&[region_over_ink(0)])).unwrap();

    let doc = lopdf::Document::load_mem(&out).unwrap();
    assert_eq!(doc.get_pages().len(), 3);
    let images: Vec<_> = doc
        .objects
        .values()
        .filter_map(|o| o.as_stream().ok())
        .filter(|s| s.dict.get(b"Subtype").and_then(|v| v.as_name()).ok() == Some(b"Image"))
        .collect();
    assert_eq!(images.len(), 3, "mỗi trang đúng một ảnh");
    for img in images {
        assert!(img.dict.get(b"ImageMask").is_err(), "không được giữ lớp mask gốc");
    }

    let info = load(&engine, &out).pages().to_vec();
    assert!((info[0].width_pt - PAGE_W_PT).abs() < 0.01);
    assert!((info[0].height_pt - PAGE_H_PT).abs() < 0.01);
    assert!((info[0].native_dpi - 300.0).abs() < 1.0, "giữ độ phân giải gốc");
}

#[test]
fn redacted_output_carries_no_metadata_from_the_source() {
    let engine = engine();
    let out = engine.redact(&load(&engine, &mrc_pdf(1)), &plan(&[])).unwrap();

    let needle = SOURCE_CREATOR.as_bytes();
    assert!(!out.windows(needle.len()).any(|w| w == needle));
    let doc = lopdf::Document::load_mem(&out).unwrap();
    assert!(doc.trailer.get(b"Info").is_err(), "không có Info");
    assert!(doc.trailer.get(b"ID").is_err(), "không mang ID của file gốc");
}

#[test]
fn region_on_a_missing_page_is_rejected() {
    let engine = engine();
    assert!(engine.redact(&load(&engine, &mrc_pdf(1)), &plan(&[region_over_ink(5)])).is_err());
}

#[test]
fn export_reports_progress_after_each_page() {
    let engine = engine();
    let seen = std::sync::Mutex::new(Vec::new());

    engine
        .redact_with_progress(&load(&engine, &mrc_pdf(3)), &plan(&[]), &|done, total| seen.lock().unwrap().push((done, total)))
        .unwrap();

    assert_eq!(seen.into_inner().unwrap(), [(1, 3), (2, 3), (3, 3)]);
}
