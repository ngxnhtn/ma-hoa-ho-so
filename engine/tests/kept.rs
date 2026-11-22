//! Áp dụng Đề xuất vào Hồ sơ và công tắc Giữ lại.

mod common;

use common::{add_entity, lines_doc};
use engine::{Case, DocumentText, EntityType, Suggestion, suggest};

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
    // Ngày sinh không còn tự Đề xuất, nhưng Đề xuất Loại này (nếu có) vẫn không gộp.
    let mut case = Case::new(doc(&["Ông Trần Văn An, sinh năm 1990; Ông Lê Văn Bình, sinh năm 1990;"]));
    let years = case.search("1990", common::EXACT).into_iter();
    let s = years.map(|r| Suggestion { entity_type: EntityType::BirthDate, category: None, mention: r.mention }).collect();
    case.apply_suggestions(s);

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

#[test]
fn frame_engine_and_imei_numbers_become_other_entities_named_after_their_cue() {
    let case = with_suggestions(&[
        "xe biển số 29A-123.45, số khung: RLHJA3907JY123456; số máy: JA39E-0123456; điện thoại có IMEI: 356789012345678",
    ]);

    let e: Vec<_> = case.entities().into_iter().map(|e| (e.label.unwrap_or_default(), e.category)).collect();
    assert_eq!(
        e,
        [
            ("Biển số #1".to_string(), None),
            ("Số khung #1".to_string(), Some("Số khung".to_string())),
            ("Số máy #1".to_string(), Some("Số máy".to_string())),
            ("IMEI #1".to_string(), Some("IMEI".to_string())),
        ]
    );
}

#[test]
fn suggesting_later_keeps_entities_marked_by_hand_and_skips_places_the_user_removed() {
    // Mở Tài liệu không Tự đề xuất, đánh dấu tay, rồi bấm Đề xuất.
    let mut case = Case::new(doc(&["Thẩm phán: Ông Nguyễn Văn An; Thư ký: Bà Lê Thị Hoa;", "Hội thẩm: Ông Trần Văn Bình"]));
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_custom_label(an, Some("Thẩm phán")).unwrap();
    let hoa = add_entity(&mut case, "Lê Thị Hoa", EntityType::Person);
    case.remove_entity(hoa);

    case.suggest_and_propagate(&EntityType::ALL);

    let e: Vec<_> = case.entities().into_iter().map(|e| (e.label.unwrap_or_default(), e.value, e.suggested)).collect();
    assert_eq!(
        e,
        [("Thẩm phán".into(), "Nguyễn Văn An".into(), false), ("Người #1".into(), "Trần Văn Bình".into(), true)]
    );
}

#[test]
fn only_the_chosen_entity_types_are_suggested_and_more_can_be_added_later() {
    let mut case = Case::new(doc(&["Bị cáo: Nguyễn Văn An, sinh năm 1990; trú tại: thôn Phúc Hòa, xã Tân Hội, huyện Đan Phượng"]));
    let types = |case: &Case| case.entities().into_iter().map(|e| e.entity_type).collect::<Vec<_>>();

    case.suggest_and_propagate(&[EntityType::Person]);
    assert_eq!(types(&case), [EntityType::Person]);

    // Bật thêm Địa chỉ trong Cài đặt rồi bấm Đề xuất lần nữa.
    case.suggest_and_propagate(&[EntityType::Person, EntityType::Address]);
    assert_eq!(types(&case), [EntityType::Person, EntityType::Address]);
}
