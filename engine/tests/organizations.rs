//! Tên nhãn của Tổ chức theo Nghị quyết 03/2017/NQ-HĐTP: giữ loại hình, thay tên
//! riêng bằng chữ cái đầu ("Công ty TNHH Bình Minh" → "Công ty TNHH B").

mod common;

use common::{EXACT, add_entity, lines_doc};
use engine::{Case, EntityType, Target};

fn suggested(lines: &[&str]) -> Case {
    let mut case = Case::new(lines_doc(&[lines]));
    common::suggest_in_the_document(&mut case, &[EntityType::Organization]).unwrap();
    case
}

fn labels(case: &Case) -> Vec<String> {
    case.entities().into_iter().map(|e| e.label.unwrap_or_default()).collect()
}

fn label_of(case: &Case, value: &str) -> Option<String> {
    case.entities().into_iter().find(|e| e.value == value).unwrap_or_else(|| panic!("không có {value}")).label
}

#[test]
fn an_organization_keeps_its_form_and_shows_the_initial_of_its_name() {
    let case = suggested(&[
        "Công ty TNHH Bình Minh; Hợp tác xã Tân Tiến; Công ty cổ phần Đông Á;",
        "Ngân hàng TMCP Ngoại thương Việt Nam chi nhánh Gia Lâm; Công ty TNHH Xây dựng Hùng Vương.",
    ]);

    assert_eq!(labels(&case), ["Công ty TNHH B", "Hợp tác xã T", "Công ty cổ phần D", "Ngân hàng TMCP N", "Công ty TNHH X"]);
}

#[test]
fn organizations_sharing_form_and_letter_are_numbered_and_kept_or_custom_ones_take_no_letter() {
    let mut case = suggested(&["Công ty TNHH Bình Minh; Công ty TNHH Bạch Đằng; Công ty TNHH Bảo An; Hợp tác xã Bình An."]);
    assert_eq!(labels(&case), ["Công ty TNHH B1", "Công ty TNHH B2", "Công ty TNHH B3", "Hợp tác xã B"]);

    let id = |case: &Case, v: &str| case.entities().into_iter().find(|e| e.value.ends_with(v)).unwrap().id;
    case.set_kept(id(&case, "Bảo An"), true).unwrap();
    assert_eq!(label_of(&case, "Công ty TNHH Bạch Đằng").as_deref(), Some("Công ty TNHH B2"));

    case.set_custom_label(id(&case, "Bạch Đằng"), Some("Công ty bị hại")).unwrap();
    assert_eq!(label_of(&case, "Công ty TNHH Bình Minh").as_deref(), Some("Công ty TNHH B"), "còn một mình mang chữ B");
}

#[test]
fn an_organization_marked_by_hand_without_a_recognised_form_is_numbered() {
    let mut case = Case::new(lines_doc(&[&["bên mua là Hoàng Long; bên bán là Công ty TNHH Hoàng Long."]]));
    let hit = |case: &Case, q: &str| case.search(q, EXACT).into_iter().map(|r| r.mention).take(1).collect::<Vec<_>>();
    let first = hit(&case, "Hoàng Long");
    case.add_mentions(Target::New { entity_type: EntityType::Organization, value: "Hoàng Long".into() }, first).unwrap();
    add_entity(&mut case, "Công ty TNHH Hoàng Long", EntityType::Organization);

    assert_eq!(label_of(&case, "Hoàng Long").as_deref(), Some("Tổ chức #1"));
    assert_eq!(label_of(&case, "Công ty TNHH Hoàng Long").as_deref(), Some("Công ty TNHH H"));
}

#[test]
fn the_text_layer_reads_the_organization_label() {
    let case = suggested(&["bị hại là Công ty TNHH Bình Minh khai"]);

    let text = case.redaction_plan(&[]).text.unwrap();

    let words: Vec<_> = text.pages[0].words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(words, ["bị", "hại", "là", "Công ty TNHH B", "khai"]);
}

#[test]
fn the_same_form_and_letter_written_in_capitals_still_counts_as_a_clash() {
    let case = suggested(&["Công ty TNHH Bình Minh ký với CÔNG TY TNHH BẢO AN."]);

    assert_eq!(labels(&case), ["Công ty TNHH B1", "CÔNG TY TNHH B2"]);
}
