//! Gộp, tách, đổi Loại thực thể và bỏ cờ Cần duyệt khi Duyệt.

mod common;

use common::{EXACT, add_entity, lines_doc};
use engine::EntityType::*;
use engine::{Case, EntityId, MentionRef};

fn case(lines: &[&str]) -> Case {
    Case::new(lines_doc(&[lines]))
}

/// (Nhãn, số Lần nhắc) của mọi Thực thể, theo thứ tự Nhãn.
fn labels(case: &Case) -> Vec<(String, usize)> {
    case.entities().into_iter().map(|e| (e.label.unwrap_or_default(), e.mentions.len())).collect()
}

/// Nhãn trên các Vùng che khi xuất, theo vị trí trên trang (dòng rồi trái sang phải).
fn plan_labels(case: &Case) -> Vec<String> {
    let mut regions = case.redaction_plan(&[]).regions;
    regions.sort_by(|a, b| (a.region.page, a.region.rect.y, a.region.rect.x).partial_cmp(&(b.region.page, b.region.rect.y, b.region.rect.x)).unwrap());
    regions.into_iter().filter_map(|r| r.label).collect()
}

#[test]
fn merging_moves_every_mention_and_renumbers_the_labels() {
    let mut case = case(&["Lê Văn An gặp Lê An và Trần Bình; Lê An về."]);
    let an = add_entity(&mut case, "Lê Văn An", Person);
    let le_an = add_entity(&mut case, "Lê An", Person);
    add_entity(&mut case, "Trần Bình", Person);

    case.merge(le_an, an).unwrap();

    assert_eq!(labels(&case), [("Người #1".into(), 3), ("Người #2".into(), 1)]);
    assert_eq!(plan_labels(&case), ["Người #1", "Người #1", "Người #2", "Người #1"]);
}

#[test]
fn splitting_makes_a_new_entity_of_the_same_type_from_the_chosen_mentions() {
    let mut case = case(&["Bị cáo Hùng gặp Hùng; sau đó Hùng về."]);
    let hung = add_entity(&mut case, "Hùng", Person);

    let other = case.split(hung, &[1]).unwrap();

    assert_eq!(labels(&case), [("Người #1".into(), 2), ("Người #2".into(), 1)]);
    let e = case.entities().into_iter().find(|e| e.id == other).unwrap();
    assert_eq!((e.entity_type, e.value.as_str()), (Person, "Hùng"));
    assert_eq!(plan_labels(&case), ["Người #1", "Người #2", "Người #1"]);
}

#[test]
fn changing_the_type_changes_the_label_and_drops_the_category_name_outside_khac() {
    let mut case = case(&["Trường Kim Liên và Trường Kim Liên"]);
    let school = add_entity(&mut case, "Trường Kim Liên", Other);
    case.set_category(school, "Trường học").unwrap();
    assert_eq!(labels(&case), [("Trường học #1".into(), 2)]);

    case.set_entity_type(school, Organization).unwrap();

    assert_eq!(labels(&case), [("Tổ chức #1".into(), 2)]);
    assert_eq!(case.entities()[0].category, None);
}

#[test]
fn reviewing_or_moving_a_flagged_mention_clears_its_flag() {
    let mut case = case(&["Bị cáo Nguyễn Văn Hùng gặp bị hại Trần Mạnh Hùng.", "Hùng bỏ chạy, Hùng ngã."]);
    let first = |case: &Case, q: &str| case.search(q, EXACT).into_iter().next().unwrap().mention;
    let m = first(&case, "Nguyễn Văn Hùng");
    let nguyen = case.add_mentions(engine::Target::New { entity_type: Person, value: m.text.clone() }, vec![m]).unwrap();
    let m = first(&case, "Trần Mạnh Hùng");
    let tran = case.add_mentions(engine::Target::New { entity_type: Person, value: m.text.clone() }, vec![m]).unwrap();
    case.propagate();
    let flags = |case: &Case, id: EntityId| case.entities().into_iter().find(|e| e.id == id).unwrap().needs_review;
    assert_eq!(flags(&case, tran), [false, true, true]);

    case.mark_reviewed(MentionRef { entity: tran, index: 1 }).unwrap();
    let moved = case.split(tran, &[2]).unwrap();
    case.merge(moved, nguyen).unwrap();

    assert_eq!(flags(&case, tran), [false, false]);
    assert_eq!(flags(&case, nguyen), [false, false]);
}

#[test]
fn bad_indices_and_unknown_entities_are_rejected() {
    let mut case = case(&["An và Bình"]);
    let an = add_entity(&mut case, "An", Person);

    assert!(case.split(an, &[3]).is_err());
    assert!(case.split(an, &[]).is_err());
    assert!(case.merge(EntityId(99), an).is_err());
    assert!(case.set_entity_type(EntityId(99), Address).is_err());
    assert!(case.mark_reviewed(MentionRef { entity: an, index: 5 }).is_err());
}

#[test]
fn merging_keeps_flags_that_nobody_resolved() {
    let mut case = case(&["Bị cáo Nguyễn Văn Hùng gặp bị hại Trần Mạnh Hùng.", "Hùng bỏ chạy; Mạnh Hùng ngã."]);
    let first = |case: &Case, q: &str| case.search(q, EXACT).into_iter().next().unwrap().mention;
    for q in ["Nguyễn Văn Hùng", "Trần Mạnh Hùng"] {
        let m = first(&case, q);
        case.add_mentions(engine::Target::New { entity_type: Person, value: q.into() }, vec![m]).unwrap();
    }
    case.propagate();
    let id = |case: &Case, v: &str| case.entities().into_iter().find(|e| e.value == v).unwrap().id;
    let m = case.search("Mạnh Hùng", EXACT).into_iter().find(|r| r.taken_by.is_none()).unwrap().mention;
    let duplicate = case.add_mentions(engine::Target::New { entity_type: Person, value: "Mạnh Hùng".into() }, vec![m]).unwrap();

    case.merge(id(&case, "Trần Mạnh Hùng"), duplicate).unwrap();

    let e = case.entities().into_iter().find(|e| e.id == duplicate).unwrap();
    let flags: Vec<_> = e.mentions.iter().map(|m| m.text.as_str()).zip(e.needs_review).collect();
    assert!(flags.contains(&("Hùng", true)), "{flags:?}");
}

#[test]
fn editing_sets_type_category_and_custom_label_at_once() {
    let mut case = case(&["Trường Kim Liên đón Lê Văn An"]);
    let school = add_entity(&mut case, "Trường Kim Liên", Person);
    add_entity(&mut case, "Lê Văn An", Person);

    case.edit_entity(school, Other, Some("Trường học"), Some("Trường của bị cáo")).unwrap();

    let e = case.entities().into_iter().find(|e| e.id == school).unwrap();
    assert_eq!((e.entity_type, e.category.as_deref(), e.label.as_deref()), (Other, Some("Trường học"), Some("Trường của bị cáo")));
    assert_eq!(plan_labels(&case), ["Trường của bị cáo", "Người #1"]);
}

#[test]
fn an_edit_whose_label_clashes_after_renumbering_changes_nothing() {
    let mut case = case(&["Lê Văn An gặp Trần Văn Bình"]);
    let an = add_entity(&mut case, "Lê Văn An", Person);
    add_entity(&mut case, "Trần Văn Bình", Person);

    // Đổi An sang Tổ chức thì Bình thành "Người #1": Nhãn tuỳ chỉnh đó bị trùng.
    assert!(case.edit_entity(an, Organization, None, Some("Người #1")).is_err());

    assert_eq!(plan_labels(&case), ["Người #1", "Người #2"]);
    assert_eq!(case.entities().into_iter().find(|e| e.id == an).unwrap().entity_type, Person);
}
