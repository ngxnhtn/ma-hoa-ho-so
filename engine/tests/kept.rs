//! Áp dụng Đề xuất vào Hồ sơ và công tắc Giữ lại.

mod common;

use common::{add_entity, lines_doc};
use engine::{Case, DocumentText, EntityType, suggest};

fn doc(lines: &[&str]) -> DocumentText {
    lines_doc(&[lines])
}

fn with_suggestions(lines: &[&str]) -> Case {
    let mut case = Case::new(doc(lines));
    let s = suggest(case.text());
    case.apply_suggestions(s);
    case
}

#[test]
fn suggestions_become_automatic_entities_grouped_when_identical() {
    let case = with_suggestions(&["Thẩm phán: Ông Nguyễn Văn An; Thư ký: Bà Lê Thị Hoa;", "Hội thẩm: Ông Nguyễn Văn An"]);

    let e: Vec<_> = case.entities().into_iter().map(|e| (e.label, e.value, e.mentions.len(), e.suggested)).collect();
    assert_eq!(
        e,
        [
            (Some("Người #1".into()), "Nguyễn Văn An".into(), 2, true),
            (Some("Người #2".into()), "Lê Thị Hoa".into(), 1, true)
        ]
    );
}

#[test]
fn entities_added_by_hand_are_not_automatic_and_suggestions_do_not_duplicate_them() {
    let mut case = Case::new(doc(&["Thẩm phán: Ông Nguyễn Văn An"]));
    add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);

    let s = suggest(case.text());
    case.apply_suggestions(s);

    let e = case.entities();
    assert_eq!(e.len(), 1);
    assert!(!e[0].suggested);
}

#[test]
fn a_kept_entity_is_not_redacted_takes_no_label_number_and_stays_copyable() {
    let mut case = with_suggestions(&["Ông Trần Văn An, Ông Lê Văn Bình, Ông Phạm Văn Chi"]);
    let binh = case.entities()[1].id;

    case.set_kept(binh, true).unwrap();

    let e = case.entities();
    let labels: Vec<_> = e.iter().filter(|e| !e.kept).map(|e| (e.label.as_deref(), e.value.as_str())).collect();
    assert_eq!(labels, [(Some("Người #1"), "Trần Văn An"), (Some("Người #2"), "Phạm Văn Chi")]);
    assert!(e.iter().any(|e| e.kept && e.value == "Lê Văn Bình"));

    let plan = case.redaction_plan(&[]);
    assert_eq!(plan.regions.len(), 2, "chỉ che hai Thực thể không Giữ lại");
    let words: Vec<_> = plan.text.unwrap().pages[0].words.iter().map(|w| w.text.clone()).collect();
    assert!(words.contains(&"Bình,".to_string()), "chữ của Thực thể Giữ lại vẫn copy được: {words:?}");
    assert!(!case.ground_truth("x.pdf").entities.iter().any(|t| t.value == "Lê Văn Bình"));

    case.set_kept(binh, false).unwrap();
    assert_eq!(case.entities()[1].label.as_deref(), Some("Người #2"));
}

#[test]
fn keeping_an_unknown_entity_is_an_error() {
    let mut case = Case::new(doc(&["x"]));
    assert!(case.set_kept(engine::EntityId(42), true).is_err());
}

#[test]
fn identical_birth_years_of_different_people_stay_separate_entities() {
    let case = with_suggestions(&["Ông Trần Văn An, sinh năm 1990; Ông Lê Văn Bình, sinh năm 1990;"]);

    let years = case.entities().into_iter().filter(|e| e.entity_type == EntityType::BirthDate).count();
    assert_eq!(years, 2, "Giữ lại năm sinh của người này không được bỏ che của người kia");
}

#[test]
fn a_kept_entity_has_no_label() {
    let mut case = with_suggestions(&["Ông Trần Văn An"]);
    let id = case.entities()[0].id;

    case.set_kept(id, true).unwrap();

    assert_eq!(case.entities()[0].label, None);
}
