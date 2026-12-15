//! Người chờ: ghi tên + vai trò trước, thêm Tài liệu (hay OCR xong) thì tự nở
//! thành Thực thể đúng luật Che đồng loạt.

mod common;

use common::{add_entity, lines_doc};
use engine::{Case, EntityType, Review};

fn doc_a() -> engine::DocumentText {
    lines_doc(&[&["Bị cáo Nguyễn Văn An; bị hại Trần Thị Bình đến."]])
}

fn doc_b() -> engine::DocumentText {
    lines_doc(&[&["Nguyễn Văn An về."]])
}

#[test]
fn wanted_spawns_immediately_with_role() {
    let mut case = Case::new(doc_a());
    case.add_wanted("Nguyễn Văn An", Some("Bị can")).unwrap();
    assert!(case.wanted().is_empty(), "trúng ngay thì hết chờ");
    let found = case.entities().into_iter().find(|e| e.value == "Nguyễn Văn An").unwrap();
    assert_eq!(found.role.as_deref(), Some("Bị can"));
    assert_eq!(found.mentions.len(), 1);
}

#[test]
fn wanted_waits_then_spawns_when_a_matching_document_arrives() {
    let mut case = Case::empty();
    case.add_document_awaiting_ocr("trong.pdf", &[engine::PageInfo { width_pt: 100.0, height_pt: 100.0, native_dpi: 72.0 }])
        .unwrap();
    case.add_wanted("Trần Thị Bình", Some("Bị hại")).unwrap();
    assert_eq!(case.wanted().len(), 1, "chưa có chữ thì chờ");
    assert!(case.entities().is_empty());

    // Tài liệu không nhắc Bình: vẫn chờ, không nở bừa.
    case.add_document("ngoai.pdf", doc_b()).unwrap();
    assert_eq!(case.wanted().len(), 1);
    assert!(case.entities().iter().all(|e| e.value != "Trần Thị Bình"));

    // Tài liệu nhắc Bình: nở đúng một Thực thể mang vai trò đã ghi.
    case.add_document("moi.pdf", doc_a()).unwrap();
    assert!(case.wanted().is_empty(), "Tài liệu mới có chữ thì nở");
    let found = case.entities().into_iter().find(|e| e.value == "Trần Thị Bình").unwrap();
    assert_eq!(found.role.as_deref(), Some("Bị hại"));
}

#[test]
fn wanted_spawns_when_ocr_finishes() {
    let mut case = Case::empty();
    let doc = case
        .add_document_awaiting_ocr("scan.pdf", &[engine::PageInfo { width_pt: 100.0, height_pt: 100.0, native_dpi: 72.0 }])
        .unwrap();
    case.add_wanted("Nguyễn Văn An", None).unwrap();
    assert_eq!(case.wanted().len(), 1);

    case.set_document_text(doc, doc_a()).unwrap();
    assert!(case.wanted().is_empty(), "OCR xong thì nở");
    let found = case.entities().into_iter().find(|e| e.value == "Nguyễn Văn An").unwrap();
    assert_eq!(found.role, None, "không ghi vai trò thì vai trò trống");
}

#[test]
fn blank_and_duplicate_wanted_are_rejected() {
    let mut case = Case::new(doc_a());
    assert!(case.add_wanted("   ", Some("Bị can")).is_err());
    case.add_wanted("Người Không Có", None).unwrap();
    assert!(case.add_wanted("người không có", None).is_err(), "trùng (kể cả khác hoa thường, dấu) thì từ chối");
    assert_eq!(case.wanted().len(), 1);
}

#[test]
fn existing_entity_gets_the_role_instead_of_waiting() {
    let mut case = Case::new(doc_a());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    assert_eq!(case.entities()[0].role, None);
    case.add_wanted("Nguyễn Văn An", Some("Bị can")).unwrap();
    assert!(case.wanted().is_empty(), "đã có Thực thể thì không chờ");
    assert_eq!(case.entities().into_iter().find(|e| e.id == an).unwrap().role.as_deref(), Some("Bị can"));
}

#[test]
fn wanted_spawns_from_given_name_only_and_unaccented_text() {
    // Chỉ nhắc Tên gọi đứng riêng.
    let mut case = Case::new(lines_doc(&[&["An đến."]]));
    case.add_wanted("Nguyễn Văn An", Some("Bị can")).unwrap();
    assert!(case.wanted().is_empty(), "Tên gọi trúng thì nở");
    let found: Vec<_> = case.entities().into_iter().filter(|e| e.value == "Nguyễn Văn An").collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].role.as_deref(), Some("Bị can"));

    // Văn bản không dấu: luật Che đồng loạt bỏ dấu khi khớp.
    let mut case = Case::new(lines_doc(&[&["Nguyen Van An den."]]));
    case.add_wanted("Nguyễn Văn An", None).unwrap();
    assert!(case.wanted().is_empty(), "không dấu vẫn trúng");
    assert_eq!(case.entities().len(), 1);

    // OCR đọc lệch một chữ (dấu): vẫn khớp theo luật Che đồng loạt.
    let mut case = Case::new(lines_doc(&[&["Khuât Văn Thanh khai."]]));
    case.add_wanted("Khuất Văn Thanh", Some("Nhân chứng")).unwrap();
    assert!(case.wanted().is_empty(), "OCR lệch dấu vẫn trúng");
    assert_eq!(case.entities()[0].role.as_deref(), Some("Nhân chứng"));
}

#[test]
fn failed_spawn_leaves_state_untouched() {
    let mut case = Case::new(doc_a());
    add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.add_wanted("Người Không Có", Some("Bị can")).unwrap();
    let values: Vec<_> = case.entities().into_iter().map(|e| (e.value, e.mentions.len())).collect();
    assert_eq!(values, [("Nguyễn Văn An".to_string(), 1)]);
    assert!(
        case.entities().into_iter().flat_map(|e| e.needs_review).all(|r| !r),
        "không trúng thì không gắn cờ Chưa chắc cho Thực thể có sẵn"
    );
    assert!(case.wanted().iter().any(|w| w.name == "Người Không Có"), "không trúng thì vẫn chờ");
}

#[test]
fn remove_matches_despite_case_and_diacritics() {
    let mut case = Case::new(doc_a());
    case.add_wanted("Người Không Có", None).unwrap();
    case.remove_wanted("người không có").unwrap();
    assert!(case.wanted().is_empty());
}

#[test]
fn remove_wanted_drops_the_entry() {
    let mut case = Case::new(doc_a());
    case.add_wanted("Người Không Có", Some("Bị can")).unwrap();
    assert_eq!(case.wanted().len(), 1);
    case.remove_wanted("Người Không Có").unwrap();
    assert!(case.wanted().is_empty());
    assert!(case.remove_wanted("Người Không Có").is_err(), "xoá hai lần thì báo lỗi");
}

#[test]
fn no_spawn_while_marking_ground_truth() {
    let mut review = Review::new(Case::empty());
    review
        .change(|s| {
            s.case_mut().add_document("scan.pdf", doc_a()).unwrap();
            Ok(())
        })
        .unwrap();
    review.set_marking_ground_truth(true).unwrap();
    review.change(|s| s.case_mut().add_wanted("Nguyễn Văn An", Some("Bị can"))).unwrap();
    assert_eq!(review.state().case().wanted().len(), 1, "đánh dấu Dữ liệu chuẩn thì chỉ chờ, không nở");
    assert!(review.state().case().entities().is_empty());
}

#[test]
fn one_entity_collects_mentions_across_documents() {
    let mut case = Case::empty();
    case.add_wanted("Nguyễn Văn An", Some("Bị can")).unwrap();
    case.add_document("a.pdf", doc_a()).unwrap();
    case.add_document("b.pdf", doc_b()).unwrap();
    let matches: Vec<_> = case.entities().into_iter().filter(|e| e.value == "Nguyễn Văn An").collect();
    assert_eq!(matches.len(), 1, "không tạo trùng Thực thể khi thêm nhiều Tài liệu");
    assert_eq!(matches[0].mentions.len(), 2);
    assert_eq!(matches[0].role.as_deref(), Some("Bị can"));
    assert!(case.wanted().is_empty());
}

#[test]
fn add_wanted_is_undoable() {
    let mut case = Case::new(doc_a());
    let mut review = Review::new(case);
    review.change(|s| s.case_mut().add_wanted("Trần Thị Bình", Some("Bị hại"))).unwrap();
    assert_eq!(review.state().case().entities().len(), 1);
    review.undo();
    assert!(review.state().case().entities().is_empty());
    assert!(review.state().case().wanted().is_empty());
}

#[test]
fn old_stored_json_without_wanted_still_loads_empty() {
    let mut case = Case::new(doc_a());
    case.add_wanted("Người Không Có", None).unwrap();
    let mut state = engine::ReviewState::default();
    *state.case_mut() = case;
    let mut value = serde_json::to_value(&state).unwrap();
    value["case"].as_object_mut().unwrap().remove("wanted");
    let back: engine::ReviewState = serde_json::from_value(value).unwrap();
    assert!(back.case().wanted().is_empty());
}
