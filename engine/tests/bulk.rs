//! Chọn nhiều Thực thể: Giữ lại/Che lại, đổi Nhãn che, Xoá, Gộp — mỗi thao tác
//! trên cả nhóm là một bước Hoàn tác, id lạ thì không đổi gì.

mod common;

use common::{add_entity, lines_doc};
use engine::{Case, EntityType, Review};

fn doc() -> engine::DocumentText {
    lines_doc(&[&[
        "Bị cáo Nguyễn Văn An và Trần Văn Bình; bị hại Lê Thị Hoa;",
        "trú tại thôn Phú Xuân. Nguyễn Văn An về.",
    ]])
}

fn people() -> (Case, engine::EntityId, engine::EntityId, engine::EntityId, engine::EntityId) {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    let binh = add_entity(&mut case, "Trần Văn Bình", EntityType::Person);
    let hoa = add_entity(&mut case, "Lê Thị Hoa", EntityType::Person);
    let addr = add_entity(&mut case, "thôn Phú Xuân", EntityType::Address);
    (case, an, binh, hoa, addr)
}

fn kept_of(review: &Review, id: engine::EntityId) -> bool {
    review.state().case().entities().into_iter().find(|e| e.id == id).unwrap().kept
}

#[test]
fn set_kept_many_marks_all_and_undo_redo_the_whole_group() {
    let (case, an, binh, hoa, _) = people();
    let mut review = Review::new(case);
    review.change(|s| s.case_mut().set_kept_many(&[an, binh], true)).unwrap();
    assert!(kept_of(&review, an) && kept_of(&review, binh));
    assert!(!kept_of(&review, hoa), "không đụng Thực thể ngoài nhóm chọn");

    review.undo();
    assert!(!kept_of(&review, an) && !kept_of(&review, binh), "một lần Hoàn tác trả cả nhóm");
    review.redo();
    assert!(kept_of(&review, an) && kept_of(&review, binh));

    review.change(|s| s.case_mut().set_kept_many(&[an, binh], false)).unwrap();
    assert!(!kept_of(&review, an) && !kept_of(&review, binh));
    review.undo();
    assert!(kept_of(&review, an) && kept_of(&review, binh));
}

#[test]
fn set_kept_many_rejects_unknown_id_without_changing_anything() {
    let (mut case, an, binh, _, _) = people();
    assert!(case.set_kept_many(&[an, engine::EntityId(9999)], true).is_err());
    assert!(!case.entities().into_iter().find(|e| e.id == an).unwrap().kept);
    assert!(!case.entities().into_iter().find(|e| e.id == binh).unwrap().kept);
}

#[test]
fn set_entity_type_many_changes_all_in_one_step_and_clears_roles() {
    let (mut case, an, _, hoa, _) = people();
    case.set_role(an, Some("Bị can")).unwrap();
    case.set_role(hoa, Some("Bị hại")).unwrap();
    let mut review = Review::new(case);

    review.change(|s| s.case_mut().set_entity_type_many(&[an, hoa], EntityType::Organization)).unwrap();
    let entities = review.state().case().entities();
    for id in [an, hoa] {
        let e = entities.iter().find(|e| e.id == id).unwrap();
        assert_eq!(e.entity_type, EntityType::Organization);
        assert_eq!(e.role, None, "rời Nhãn che Người thì mất vai trò");
    }

    review.undo();
    let entities = review.state().case().entities();
    for (id, role) in [(an, "Bị can"), (hoa, "Bị hại")] {
        let e = entities.iter().find(|e| e.id == id).unwrap();
        assert_eq!(e.entity_type, EntityType::Person);
        assert_eq!(e.role.as_deref(), Some(role), "Hoàn tác trả cả Nhãn che lẫn vai trò");
    }
}

#[test]
fn set_entity_type_many_rejects_unknown_id_without_partial_change() {
    let (mut case, an, _, hoa, _) = people();
    assert!(case.set_entity_type_many(&[an, engine::EntityId(9999)], EntityType::Organization).is_err());
    let entities = case.entities();
    assert_eq!(entities.iter().find(|e| e.id == an).unwrap().entity_type, EntityType::Person);
    assert_eq!(entities.iter().find(|e| e.id == hoa).unwrap().entity_type, EntityType::Person);
}

#[test]
fn set_entity_type_many_clears_category_when_leaving_other() {
    let mut case = Case::new(lines_doc(&[&["Trường Chu Văn An và Nguyễn Văn An."]]));
    let school = add_entity(&mut case, "Trường Chu Văn An", EntityType::Other);
    case.set_category(school, "Trường học").unwrap();
    case.set_entity_type_many(&[school], EntityType::Address).unwrap();
    let e = case.entities().into_iter().find(|e| e.id == school).unwrap();
    assert_eq!(e.entity_type, EntityType::Address);
    assert_eq!(e.category, None, "rời Nhãn che Khác thì mất Nhãn che tự đặt");
}

#[test]
fn remove_entities_removes_the_whole_group_and_one_undo_restores_it() {
    let (case, an, binh, hoa, _) = people();
    let mut review = Review::new(case);
    let before: usize = review.state().case().entities().iter().map(|e| e.mentions.len()).sum();

    review.change(|s| s.case_mut().remove_entities(&[an, binh])).unwrap();
    let left = review.state().case().entities();
    assert!(left.iter().all(|e| e.id != an && e.id != binh));
    assert!(left.iter().any(|e| e.id == hoa), "không xoá Thực thể ngoài nhóm chọn");
    assert_eq!(left.len(), 2, "còn Hoa và Địa chỉ");

    review.undo();
    let after: usize = review.state().case().entities().iter().map(|e| e.mentions.len()).sum();
    assert_eq!(after, before, "Hoàn tác trả lại mọi Thực thể và Lần nhắc");
    assert!(review.state().case().entities().iter().any(|e| e.id == an));
    assert!(review.state().case().entities().iter().any(|e| e.id == binh));

    review.redo();
    let again = review.state().case().entities();
    assert!(again.iter().all(|e| e.id != an && e.id != binh), "Làm lại xoá lại cả nhóm");
}

#[test]
fn remove_entities_rejects_unknown_id_without_partial_change() {
    let (mut case, an, _, _, _) = people();
    assert!(case.remove_entities(&[an, engine::EntityId(9999)]).is_err());
    assert!(case.entities().iter().any(|e| e.id == an), "id lạ thì không xoá ai");
}

#[test]
fn merge_many_moves_everything_into_the_target_in_one_step() {
    let (mut case, an, binh, hoa, _) = people();
    case.set_color(an, engine::RedactionColor::Blue).unwrap();
    case.set_role(an, Some("Bị can")).unwrap();
    let mentions_before = case.entities().iter().find(|e| e.id == an).unwrap().mentions.len()
        + case.entities().iter().find(|e| e.id == binh).unwrap().mentions.len()
        + case.entities().iter().find(|e| e.id == hoa).unwrap().mentions.len();
    let total_before = case.entities().len();
    let mut review = Review::new(case);

    review.change(|s| s.case_mut().merge_many(&[binh, hoa], an)).unwrap();
    let entities = review.state().case().entities();
    assert_eq!(entities.len(), total_before - 2, "còn đích, Địa chỉ và các Thực thể khác");
    let target = entities.iter().find(|e| e.id == an).unwrap();
    assert_eq!(target.mentions.len(), mentions_before);
    assert_eq!(target.color, engine::RedactionColor::Blue);
    assert_eq!(target.role.as_deref(), Some("Bị can"));

    review.undo();
    assert_eq!(review.state().case().entities().len(), total_before, "một lần Hoàn tác trả cả nhóm");
    review.redo();
    assert_eq!(review.state().case().entities().len(), total_before - 2);
}

#[test]
fn merge_many_accepts_target_inside_selection_and_ignores_duplicates() {
    let (case, an, binh, hoa, _) = people();
    let mentions_before: usize = case
        .entities()
        .iter()
        .filter(|e| e.id == an || e.id == binh || e.id == hoa)
        .map(|e| e.mentions.len())
        .sum();
    let mut review = Review::new(case);
    review.change(|s| s.case_mut().merge_many(&[an, binh, binh, hoa], an)).unwrap();
    let entities = review.state().case().entities();
    assert!(entities.iter().all(|e| e.id != binh && e.id != hoa));
    let target = entities.iter().find(|e| e.id == an).unwrap();
    assert_eq!(target.mentions.len(), mentions_before, "đích nhận đủ Lần nhắc của cả nhóm");
}

#[test]
fn merge_many_target_adopts_role_and_color_from_first_source_only() {
    let (mut case, an, binh, hoa, _) = people();
    case.set_role(binh, Some("Bị hại")).unwrap();
    case.set_color(binh, engine::RedactionColor::Blue).unwrap();
    case.set_role(hoa, Some("Nhân chứng")).unwrap();
    case.set_color(hoa, engine::RedactionColor::Green).unwrap();
    case.merge_many(&[binh, hoa], an).unwrap();
    let target = case.entities().into_iter().find(|e| e.id == an).unwrap();
    assert_eq!(target.role.as_deref(), Some("Bị hại"));
    assert_eq!(target.color, engine::RedactionColor::Blue);
}

#[test]
fn merge_rejects_mixing_kept_and_redacted_entities() {
    let (mut case, an, binh, _, _) = people();
    case.set_kept(an, true).unwrap();
    assert!(case.merge(binh, an).is_err(), "gộp Thực thể đang che vào đích Giữ lại sẽ làm hở chữ");
    assert!(case.merge(an, binh).is_err());
    assert_eq!(case.entities().len(), 4, "lỗi thì không đổi gì");
}

#[test]
fn merge_many_rejects_mixed_kept_without_partial_change() {
    let (mut case, an, binh, hoa, _) = people();
    case.set_kept(hoa, true).unwrap();
    // Hoa (Giữ lại) đứng sau Bình: vẫn phải từ chối trước khi gộp Bình.
    assert!(case.merge_many(&[binh, hoa], an).is_err());
    let entities = case.entities();
    assert_eq!(entities.len(), 4);
    assert!(entities.iter().any(|e| e.id == binh), "Bình chưa bị gộp dở");
}

#[test]
fn merge_many_rejects_unknown_id_without_partial_change() {
    let (mut case, an, binh, _, _) = people();
    assert!(case.merge_many(&[binh, engine::EntityId(9999)], an).is_err());
    assert!(case.entities().iter().any(|e| e.id == binh), "id lạ thì không gộp ai");
}
