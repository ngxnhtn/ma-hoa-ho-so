//! Kiểm tra rò rỉ: tìm giá trị gốc trong lớp chữ và trên ảnh (OCR lại) của Bản đã che.

mod common;

use common::*;
use engine::{Case, EntityType, Leak, LeakPlace};

fn values(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn places(leaks: &[Leak], value: &str) -> Vec<LeakPlace> {
    let mut p: Vec<_> = leaks.iter().filter(|l| l.value == value).map(|l| l.place).collect();
    p.sort();
    p
}

#[test]
fn a_value_left_unredacted_is_found_in_the_text_layer_and_in_the_image() {
    let engine = engine();
    let (pdf, text) = text_pdf_with_text(&[&["Bị cáo Nguyễn Văn Thành", "sinh năm 1986 tại Hà Nội"]]);
    let mut case = Case::new(text);
    add_entity(&mut case, "Nguyễn Văn Thành", EntityType::Person); // quên che "Hà Nội"
    let out = engine.redact(&load(&engine, &pdf), &case.redaction_plan(&[])).unwrap();

    let leaks = engine.find_leaks(&load(&engine, &out), &values(&["Nguyễn Văn Thành", "Hà Nội"]), &tesseract()).unwrap();

    assert_eq!(places(&leaks, "Hà Nội"), [LeakPlace::TextLayer, LeakPlace::Image]);
    assert!(places(&leaks, "Nguyễn Văn Thành").is_empty(), "{leaks:?}");
    assert!(leaks.iter().all(|l| l.page == 0));
}

#[test]
fn a_fully_redacted_document_has_no_leaks() {
    let engine = engine();
    let (pdf, text) = text_pdf_with_text(&[&["Bị cáo Nguyễn Văn Thành", "sinh năm 1986 tại Hà Nội"]]);
    let mut case = Case::new(text);
    add_entity(&mut case, "Nguyễn Văn Thành", EntityType::Person);
    add_entity(&mut case, "Hà Nội", EntityType::Address);
    let out = engine.redact(&load(&engine, &pdf), &case.redaction_plan(&[])).unwrap();

    let leaks = engine.find_leaks(&load(&engine, &out), &values(&["Nguyễn Văn Thành", "Hà Nội"]), &tesseract()).unwrap();

    assert!(leaks.is_empty(), "{leaks:?}");
}

#[test]
fn multi_word_values_are_found_even_without_diacritics_in_the_output() {
    let engine = engine();
    let pdf = text_pdf(&[&["Bi cao Nguyen Van Thanh khai"]]);

    let leaks = engine.find_leaks(&load(&engine, &pdf), &values(&["Nguyễn Văn Thành"]), &tesseract()).unwrap();

    assert_eq!(places(&leaks, "Nguyễn Văn Thành"), [LeakPlace::Image]);
}

#[test]
fn single_word_values_must_match_exactly_to_avoid_false_alarms() {
    let engine = engine();
    let pdf = text_pdf(&[&["ăn uống tại Ấn Độ"]]);

    assert!(engine.find_leaks(&load(&engine, &pdf), &values(&["An"]), &tesseract()).unwrap().is_empty());

    let pdf = text_pdf(&[&["bị cáo An khai"]]);
    assert_eq!(places(&engine.find_leaks(&load(&engine, &pdf), &values(&["An"]), &tesseract()).unwrap(), "An"), [LeakPlace::Image]);
}

#[test]
fn single_word_values_are_case_sensitive() {
    let engine = engine();
    let pdf = text_pdf(&[&["tại đây an toàn"]]);

    assert!(engine.find_leaks(&load(&engine, &pdf), &values(&["An"]), &tesseract()).unwrap().is_empty());
}

#[test]
fn values_without_two_words_of_letters_must_match_exactly() {
    let engine = engine();
    let pdf = text_pdf(&[&["sinh ngày 12/03/1991"]]);

    assert!(engine.find_leaks(&load(&engine, &pdf), &values(&["12/03/1990"]), &tesseract()).unwrap().is_empty());
    let pdf = text_pdf(&[&["sinh ngày 12/03/1990"]]);
    assert_eq!(places(&engine.find_leaks(&load(&engine, &pdf), &values(&["12/03/1990"]), &tesseract()).unwrap(), "12/03/1990"), [
        LeakPlace::Image
    ]);
}

/// Ngoại lệ cho Nhãn chữ cái của Che Tên gọi chỉ áp cho chữ cuối (Tên gọi) đúng
/// chữ cái đầu của nó: OCR đọc "Lê" thành "L" thì "L Văn An" vẫn là Rò rỉ.
#[test]
fn a_letter_standing_anywhere_but_in_place_of_the_given_name_is_still_a_leak() {
    let engine = engine();
    let pdf = text_pdf(&[&["bị cáo L Văn An khai"]]);

    let leaks = engine.find_leaks(&load(&engine, &pdf), &values(&["Lê Văn An"]), &tesseract()).unwrap();

    assert_eq!(places(&leaks, "Lê Văn An"), [LeakPlace::Image]);
}

/// Tên nhãn của Tổ chức ("Công ty TNHH H") khớp gần đúng "Công ty TNHH Hà" (tên
/// một chữ, từ ngắn được sai một ký tự): đó là Tên nhãn, không phải Rò rỉ.
#[test]
fn an_organization_label_is_not_mistaken_for_the_name_it_replaced() {
    let engine = engine();
    let (pdf, text) = text_pdf_with_text(&[&["bị hại là Công ty TNHH Hà khai"]]);
    let mut case = Case::new(text);
    add_entity(&mut case, "Công ty TNHH Hà", EntityType::Organization);
    assert_eq!(case.entities()[0].label.as_deref(), Some("Công ty TNHH H"));
    let out = engine.redact(&load(&engine, &pdf), &case.redaction_plan(&[])).unwrap();

    let leaks = engine.find_leaks(&load(&engine, &out), &values(&["Công ty TNHH Hà"]), &tesseract()).unwrap();

    assert!(leaks.is_empty(), "{leaks:?}");
}

/// Ngoại lệ chỉ áp khi chữ cái thay cả tên riêng: còn chữ nào của tên ("An"
/// trong "Công ty TNHH Hà An") thì vẫn là Rò rỉ.
#[test]
fn an_organization_letter_followed_by_the_rest_of_its_name_is_still_a_leak() {
    let engine = engine();
    let pdf = text_pdf(&[&["bị hại là Công ty TNHH H An khai"]]);

    let leaks = engine.find_leaks(&load(&engine, &pdf), &values(&["Công ty TNHH Hà An"]), &tesseract()).unwrap();

    assert_eq!(places(&leaks, "Công ty TNHH Hà An"), [LeakPlace::Image]);
}
