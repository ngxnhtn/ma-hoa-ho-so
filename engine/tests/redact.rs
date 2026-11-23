mod common;

use common::*;
use engine::{ColorMode, ExportOptions, RedactionRegion};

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
        .redact_with_progress(&load(&engine, &mrc_pdf(3)), &plan(&[]), &ExportOptions::default(), &|done, total| {
            seen.lock().unwrap().push((done, total))
        })
        .unwrap();

    assert_eq!(seen.into_inner().unwrap(), [(1, 3), (2, 3), (3, 3)]);
}

fn export(pdf: &[u8], regions: &[RedactionRegion], options: ExportOptions) -> Vec<u8> {
    let engine = engine();
    engine.redact_with_progress(&load(&engine, pdf), &plan(regions), &options, &|_, _| {}).unwrap()
}

/// Ảnh (XObject Image) trong một PDF.
fn images(pdf: &[u8]) -> Vec<lopdf::Stream> {
    let doc = lopdf::Document::load_mem(pdf).unwrap();
    doc.objects
        .into_values()
        .filter_map(|o| o.as_stream().ok().cloned())
        .filter(|s| s.dict.get(b"Subtype").and_then(|v| v.as_name()).ok() == Some(b"Image"))
        .collect()
}

fn color_space_and_bits(img: &lopdf::Stream) -> (String, i64) {
    let cs = img.dict.get(b"ColorSpace").and_then(|v| v.as_name()).unwrap();
    (String::from_utf8_lossy(cs).into_owned(), img.dict.get(b"BitsPerComponent").and_then(|v| v.as_i64()).unwrap())
}

#[test]
fn gray_export_writes_each_page_as_a_gray_image() {
    let out = export(&mrc_pdf(2), &[], ExportOptions { color: ColorMode::Gray, ..Default::default() });

    let imgs = images(&out);
    assert_eq!(imgs.len(), 2);
    for img in &imgs {
        assert_eq!(color_space_and_bits(img), ("DeviceGray".into(), 8));
    }
}

fn exported_dpi(out: &[u8]) -> f32 {
    let engine = engine();
    load(&engine, out).pages()[0].native_dpi
}

#[test]
fn export_resolution_is_capped_but_never_above_the_scan() {
    let at = |dpi| export(&mrc_pdf(1), &[], ExportOptions { max_dpi: Some(dpi), ..Default::default() });

    assert!((exported_dpi(&at(150.0)) - 150.0).abs() < 1.0, "{}", exported_dpi(&at(150.0)));
    // Ảnh scan 300dpi: không phóng to lên 600.
    assert!((exported_dpi(&at(600.0)) - 300.0).abs() < 1.0, "{}", exported_dpi(&at(600.0)));
}

#[test]
fn black_and_white_export_writes_each_page_as_a_one_bit_image() {
    let out = export(&mrc_pdf(1), &[], ExportOptions { color: ColorMode::BlackWhite, ..Default::default() });

    let imgs = images(&out);
    assert_eq!(imgs.len(), 1);
    assert_eq!(color_space_and_bits(&imgs[0]), ("DeviceGray".into(), 1));
    let engine = engine();
    let img = engine.render_page(&load(&engine, &out), 0, 300.0).unwrap();
    // Chữ vẫn đen; nền giấy trắng ngà (độ sáng ~248) thành trắng hẳn.
    assert!(mean_luma(&img, 300.0, INK) < 30.0);
    assert!(mean_luma(&img, 300.0, BLANK) > 254.0, "{}", mean_luma(&img, 300.0, BLANK));
}

#[test]
fn redaction_regions_stay_solid_in_every_color_mode_resolution_and_quality() {
    for color in [ColorMode::Color, ColorMode::Gray, ColorMode::BlackWhite] {
        for (max_dpi, jpeg_quality) in [(None, 95), (Some(75.0), 50)] {
            let options = ExportOptions { color, max_dpi, jpeg_quality };
            let out = export(&mrc_pdf(1), &[region(0, BLANK)], options);

            // Ở đúng độ phân giải đã xuất: mọi pixel bên trong đều tối.
            let dpi = exported_dpi(&out);
            let engine = engine();
            let img = engine.render_page(&load(&engine, &out), 0, dpi).unwrap();
            assert!(max_luma(&img, dpi, BLANK) < 40.0, "{options:?}: {}", max_luma(&img, dpi, BLANK));
        }
    }
}

#[test]
fn lower_jpeg_quality_gives_a_smaller_file() {
    let size = |jpeg_quality| export(&mrc_pdf(1), &[], ExportOptions { jpeg_quality, ..Default::default() }).len();

    assert!(size(50) < size(95), "{} >= {}", size(50), size(95));
}
