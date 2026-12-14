//! Vai trò của Người: gán, đổi Nhãn che thì mất, gộp/tách giữ đúng, kho cũ
//! không có trường vai trò vẫn mở được, Bảng đối chiếu có cột Vai trò.

mod common;

use common::{add_entity, lines_doc};
use engine::{Case, EntityType, ReviewState};

fn doc() -> engine::DocumentText {
    lines_doc(&[&["Bị cáo Nguyễn Văn An; bị hại Trần Thị Bình đến.", "Nguyễn Văn An về."]])
}

#[test]
fn role_defaults_to_none_and_is_trimmed() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    assert_eq!(case.entities()[0].role, None);
    case.set_role(an, Some("  Bị can  ")).unwrap();
    assert_eq!(case.entities()[0].role.as_deref(), Some("Bị can"));
}

#[test]
fn empty_role_clears() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_role(an, Some("Bị can")).unwrap();
    case.set_role(an, Some("   ")).unwrap();
    assert_eq!(case.entities()[0].role, None);
    case.set_role(an, Some("Bị can")).unwrap();
    case.set_role(an, None).unwrap();
    assert_eq!(case.entities()[0].role, None);
}

#[test]
fn changing_type_away_from_person_clears_role() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_role(an, Some("Bị can")).unwrap();
    case.set_entity_type(an, EntityType::Address).unwrap();
    assert_eq!(case.entities()[0].role, None);
}

#[test]
fn merge_keeps_target_role_and_adopts_when_empty() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    let binh = add_entity(&mut case, "Trần Thị Bình", EntityType::Person);
    case.set_role(an, Some("Bị can")).unwrap();
    // Gộp vào Thực thể đã có vai trò: giữ vai trò của nó.
    case.merge(binh, an).unwrap();
    assert_eq!(case.entities()[0].role.as_deref(), Some("Bị can"));
    assert_eq!(case.entities()[0].mentions.len(), 3);

    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    let binh = add_entity(&mut case, "Trần Thị Bình", EntityType::Person);
    case.set_role(an, Some("Bị can")).unwrap();
    // Gộp vào Thực thể chưa có vai trò: nhận vai trò của Thực thể bị gộp.
    case.merge(an, binh).unwrap();
    assert_eq!(case.entities()[0].role.as_deref(), Some("Bị can"));
}

#[test]
fn split_leaves_the_new_entity_without_role() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_role(an, Some("Bị can")).unwrap();
    let fresh = case.split(an, &[1]).unwrap();
    let role_of = |id: engine::EntityId| case.entities().into_iter().find(|e| e.id == id).unwrap().role.clone();
    assert_eq!(role_of(an).as_deref(), Some("Bị can"));
    assert_eq!(role_of(fresh), None);
}

#[test]
fn role_rejected_for_non_person() {
    let mut case = Case::new(lines_doc(&[&["thôn Phú Xuân, xã An Hòa"]]));
    let addr = add_entity(&mut case, "thôn Phú Xuân", EntityType::Address);
    assert!(case.set_role(addr, Some("Bị can")).is_err());
    assert_eq!(case.entities()[0].role, None);
}

#[test]
fn role_assignment_is_undoable() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    let mut review = engine::Review::new(case);
    review.change(|s| s.case_mut().set_role(an, Some("Bị can"))).unwrap();
    assert_eq!(review.state().case().entities()[0].role.as_deref(), Some("Bị can"));
    review.undo();
    assert_eq!(review.state().case().entities()[0].role, None);
}

#[test]
fn role_never_leaks_into_the_redaction_plan() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_role(an, Some("Bị can")).unwrap();
    let plan = case.redaction_plan_for(case.documents()[0].id, &[]).unwrap();
    let mut shown = Vec::new();
    for r in &plan.regions {
        if let Some(label) = &r.label {
            shown.push(label.clone());
        }
    }
    if let Some(text) = &plan.text {
        for page in &text.pages {
            for word in &page.words {
                shown.push(word.text.clone());
            }
        }
    }
    assert!(!shown.iter().any(|s| s.contains("Bị can")), "vai trò lộ vào bản che: {shown:?}");
}

#[test]
fn reference_table_has_a_role_column() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_role(an, Some("Bị can")).unwrap();
    add_entity(&mut case, "Trần Thị Bình", EntityType::Person);

    let table = case.reference_table("ban-an.pdf");
    let row = table.rows.iter().find(|r| r.value == "Nguyễn Văn An").unwrap();
    assert_eq!(row.role.as_deref(), Some("Bị can"));

    let csv = String::from_utf8(table.to_csv()).unwrap();
    let header = csv.lines().next().unwrap();
    assert!(header.contains("Vai trò"), "thiếu cột Vai trò: {header}");
    let line = csv.lines().find(|l| l.contains("Nguyễn Văn An")).unwrap();
    assert!(line.contains("Bị can"), "dòng thiếu vai trò: {line}");
}

#[test]
fn old_stored_json_without_role_still_loads_with_empty_role() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_role(an, Some("Bị can")).unwrap();
    let mut state = ReviewState::default();
    *state.case_mut() = case;

    // Giả lập kho lưu từ trước khi có trường vai trò: xoá mọi khoá "role".
    let mut value = serde_json::to_value(&state).unwrap();
    for entity in value["case"]["entities"].as_array_mut().unwrap() {
        entity.as_object_mut().unwrap().remove("role");
    }
    let back: ReviewState = serde_json::from_value(value).unwrap();
    let entities = back.case().entities();
    assert_eq!(entities.len(), 1);
    assert!(entities.iter().all(|e| e.role.is_none()));
}
