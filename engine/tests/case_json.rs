//! Lưu Hồ sơ ra JSON và dựng lại: mở lại Hồ sơ ra đúng từng phần (ticket 31).

mod common;

use common::{add_entity, lines_doc};
use engine::EntityType::*;
use engine::{Case, EntityType, PersonRedaction};

/// Hồ sơ mẫu: hai Tài liệu (một chưa OCR xong), hai Thực thể, một chỗ Chưa chắc,
/// một Lần nhắc đã bỏ, một đã xác nhận, Che Tên gọi.
fn sample() -> Case {
    let mut case = Case::empty();
    case.add_document(
        "cao-trang.pdf",
        lines_doc(&[&["Bị can Nguyễn Văn An, sinh năm 1985.", "Ngày 5/3 bị can An đến nhà bị hại."]]),
    )
    .unwrap();
    case.add_document_awaiting_ocr("ban-an.pdf", &[engine::PageInfo { width_pt: 600.0, height_pt: 800.0, native_dpi: 300.0 }])
        .unwrap();
    add_entity(&mut case, "Nguyễn Văn An", Person);
    case.propagate();
    let an = case.entities().into_iter().find(|e| e.value == "Nguyễn Văn An").unwrap();
    assert!(an.mentions.len() >= 2, "Che đồng loạt bắt được cả tên gọi");
    // Bỏ một Lần nhắc rồi xác nhận chỗ còn lại.
    case.remove_mention(engine::MentionRef { entity: an.id, index: an.mentions.len() - 1 }).unwrap();
    let rest = case.entities().into_iter().find(|e| e.value == "Nguyễn Văn An").unwrap();
    let at = engine::MentionRef { entity: rest.id, index: 0 };
    case.move_mention(at, rest.id).unwrap();
    case.set_person_redaction(PersonRedaction::GivenName);
    case
}

fn entity(case: &Case, value: &str) -> engine::LabeledEntity {
    case.entities().into_iter().find(|e| e.value == value).expect("có Thực thể này")
}

#[test]
fn a_case_round_trips_through_json() {
    let case = sample();
    let json = serde_json::to_string(&case).expect("Hồ sơ ghi ra JSON được");
    let back: Case = serde_json::from_str(&json).expect("JSON dựng lại được Hồ sơ");

    assert_eq!(back.documents().len(), case.documents().len());
    assert_eq!(back.documents(), case.documents());
    assert_eq!(entity(&back, "Nguyễn Văn An"), entity(&case, "Nguyễn Văn An"));
    assert_eq!(back.person_redaction(), PersonRedaction::GivenName);
    assert_eq!(back.text().pages.len(), case.text().pages.len());
    assert_eq!(back.entities(), case.entities());
}

/// Hồ sơ vừa mới mở lại (chưa OCR xong Tài liệu nào thêm vào) nhận được OCR
/// như hồ sơ gốc: `set_document_text` vẫn báo lỗi khi OCR hai lần như cũ.
#[test]
fn a_reopened_case_still_accepts_ocr_for_its_awaiting_documents() {
    let case = sample();
    let json = serde_json::to_string(&case).unwrap();
    let mut back: Case = serde_json::from_str(&json).unwrap();

    let awaiting = back.documents().into_iter().find(|d| !d.has_text).expect("có Tài liệu chưa OCR xong");
    let text = lines_doc(&[&["Bị cáo Nguyễn Văn An bị xử phạt 3 năm tù."]]);
    back.set_document_text(awaiting.id, text).expect("OCR xong gắn được vào Tài liệu giữ chỗ");
    let an = entity(&back, "Nguyễn Văn An");
    assert!(
        !an.mentions.is_empty() && !an.needs_review.is_empty(),
        "Che đồng loạt gắn thêm Lần nhắc ở Tài liệu mới"
    );
}

/// Thực thể sau roundtrip vẫn sửa được như trước (Giữ lại, Tên nhãn tuỳ chỉnh).
#[test]
fn entities_of_a_reopened_case_still_behave() {
    let case = sample();
    let json = serde_json::to_string(&case).unwrap();
    let mut back: Case = serde_json::from_str(&json).unwrap();

    let an = entity(&back, "Nguyễn Văn An");
    back.set_custom_label(an.id, Some("Bị can A")).unwrap();
    let an = entity(&back, "Nguyễn Văn An");
    assert_eq!(an.label.as_deref(), Some("Bị can A"));
    assert_eq!(an.custom_label.as_deref(), Some("Bị can A"));
    back.set_kept(an.id, true).unwrap();
    let an = entity(&back, "Nguyễn Văn An");
    assert!(an.kept);
    assert!(an.label.is_none(), "Giữ lại không có Tên nhãn");
    assert_eq!(an.custom_label.as_deref(), Some("Bị can A"));
}

/// Dùng EntityType để bộ lọc không báo unused; test thật ở trên.
#[test]
fn entity_type_round_trips() {
    for t in EntityType::ALL {
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(t, serde_json::from_str::<EntityType>(&json).unwrap());
    }
}
