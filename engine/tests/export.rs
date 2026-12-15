//! Xuất Bản đã che có Nhãn và lớp chữ ẩn.

mod common;

use common::*;
use engine::{Case, EntityType};

fn add(case: &mut Case, query: &str, entity_type: EntityType) {
    add_entity(case, query, entity_type);
}

#[test]
fn text_layer_shows_labels_instead_of_redacted_values_and_keeps_the_other_words() {
    let engine = engine();
    let (pdf, text) = text_pdf_with_text(&[&["Bị cáo Nguyễn Văn Thành", "sinh năm 1986, trú tại Hà Nội"]]);
    let mut case = Case::new(text);
    add(&mut case, "Nguyễn Văn Thành", EntityType::Person);
    add(&mut case, "Hà Nội", EntityType::Address);

    let out = engine.redact(&load(&engine, &pdf), &case.redaction_plan(&[])).unwrap();

    let copied = engine.page_text(&load(&engine, &out), 0).unwrap();
    for kept in ["Bị", "cáo", "Người #1", "sinh", "năm", "1986", "Địa chỉ #1"] {
        assert!(copied.contains(kept), "thiếu {kept:?} trong {copied:?}");
    }
    for hidden in ["Nguyễn", "Văn", "Thành", "Hà", "Nội"] {
        assert!(!copied.contains(hidden), "lộ {hidden:?} trong {copied:?}");
    }
}

#[test]
fn the_text_layer_and_its_font_are_stored_compressed() {
    let engine = engine();
    let (pdf, text) = text_pdf_with_text(&[&["Bị cáo Nguyễn Văn Thành"]]);

    let out = engine.redact(&load(&engine, &pdf), &Case::new(text).redaction_plan(&[])).unwrap();

    // Font nhúng nặng 631 KB khi không nén, hơn cả ảnh trang ở kiểu Đen trắng.
    let doc = lopdf::Document::load_mem(&out).unwrap();
    let streams: Vec<_> = doc
        .objects
        .values()
        .filter_map(|o| o.as_stream().ok())
        .filter(|s| s.dict.get(b"Subtype").and_then(|v| v.as_name()).ok() != Some(b"Image"))
        .collect();
    assert!(streams.len() >= 3, "nội dung trang, font, ToUnicode");
    for s in streams {
        let filter = s.dict.get(b"Filter").and_then(|f| f.as_name()).ok();
        assert_eq!(filter, Some(&b"FlateDecode"[..]), "{:?}", s.dict);
    }
}

#[test]
fn words_under_a_hand_drawn_region_are_removed_from_the_text_layer() {
    let engine = engine();
    let (pdf, text) = text_pdf_with_text(&[&["sinh năm 1986 tại Hà Nội"]]);
    let year = text.pages[0].words[2].bbox;
    let case = Case::new(text);

    let manual = engine::RedactionRegion { page: 0, rect: year };
    let out = engine.redact(&load(&engine, &pdf), &case.redaction_plan(&[manual])).unwrap();

    let copied = engine.page_text(&load(&engine, &out), 0).unwrap();
    assert!(!copied.contains("1986"), "{copied:?}");
    assert!(copied.contains("Hà Nội"), "{copied:?}");
}

#[test]
fn mention_boxes_cover_the_ocr_words_with_a_small_margin() {
    let (_, text) = text_pdf_with_text(&[&["Bị cáo Nguyễn Văn Thành khai"]]);
    let words = text.pages[0].words.clone();
    let mut case = Case::new(text);
    add(&mut case, "Nguyễn Văn Thành", EntityType::Person);

    let r = case.redaction_plan(&[]).regions[0].region.rect;

    let ink = words[2].bbox.union(&words[4].bbox);
    assert!(r.x <= ink.x - 0.9 && r.y <= ink.y - 0.9, "{r:?} / {ink:?}");
    assert!(r.right() >= ink.right() + 0.9 && r.bottom() >= ink.bottom() + 0.9, "{r:?} / {ink:?}");
}

#[test]
fn a_box_too_short_for_its_label_is_widened_and_the_label_is_drawn_inside() {
    let engine = engine();
    let (pdf, text) = text_pdf_with_text(&[&["Bị cáo An khai nhận"]]);
    let an = text.pages[0].words[2].bbox;
    let mut case = Case::new(text);
    add(&mut case, "An", EntityType::Person);

    let plan = case.redaction_plan(&[]);
    let b = &plan.regions[0];
    assert_eq!(b.label.as_deref(), Some("Người #1"));
    // "An" quá hẹp cho "Người #1" kể cả khi thu nhỏ chữ Nhãn tới cỡ nhỏ nhất.
    let widened = b.region.rect.width - (an.width + 2.0);
    assert!(widened > 1.0, "ô phải nới cho vừa Nhãn: {:?}", b.region.rect);
    let (left, right) = (an.x - 1.0 - b.region.rect.x, b.region.rect.right() - an.right() - 1.0);
    assert!((left - right).abs() < 0.01 && left > 0.0, "nới đều hai bên: {left} / {right}");

    let out = engine.redact(&load(&engine, &pdf), &plan).unwrap();
    let img = engine.render_page(&load(&engine, &out), 0, 300.0).unwrap();
    let r = b.region.rect;
    let area = (r.x, r.y, r.width, r.height);
    // Người mặc định ô vàng chữ đen.
    assert!(mean_luma(&img, 300.0, area) > 140.0, "ô Người phải chủ yếu là vàng");
    let s = 300.0 / 72.0;
    let (x0, y0) = ((r.x * s) as u32, (r.y * s) as u32);
    let (x1, y1) = ((r.right() * s) as u32, (r.bottom() * s) as u32);
    let darkest = (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .map(|(x, y)| {
            let p = img.get_pixel(x, y).0;
            (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0
        })
        .fold(f32::MAX, f32::min);
    assert!(darkest < 60.0, "phải có chữ Nhãn màu đen: {darkest}");
}

#[test]
fn every_region_of_a_mention_broken_across_lines_gets_a_labelled_box() {
    let (_, text) = text_pdf_with_text(&[&["Mẹ đẻ: Khuất Thị", "Bình, sinh năm 1963"]]);
    let mut case = Case::new(text);
    add(&mut case, "Khuất Thị Bình", EntityType::Person);

    let plan = case.redaction_plan(&[]);

    let labels: Vec<_> = plan.regions.iter().map(|b| b.label.as_deref()).collect();
    assert_eq!(labels, [Some("Người #1"), Some("Người #1")]);
}

#[test]
fn hand_drawn_regions_are_unlabelled_boxes_in_the_plan() {
    let (_, text) = text_pdf_with_text(&[&["Bị cáo"]]);
    let case = Case::new(text);

    let plan = case.redaction_plan(&[region(0, BLANK)]);

    assert_eq!(plan.regions.len(), 1);
    assert_eq!(plan.regions[0].label, None);
    assert_eq!(plan.regions[0].region, region(0, BLANK));
}
