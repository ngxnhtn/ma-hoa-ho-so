//! Loại "Khác" có tên tự đặt và Nhãn tuỳ chỉnh.

mod common;

use common::{add_entity, lines_doc};
use engine::{Case, EntityType, GroundTruth};

fn doc(lines: &[&str]) -> engine::DocumentText {
    lines_doc(&[lines])
}

fn labels(case: &Case) -> Vec<(String, String)> {
    case.entities().into_iter().map(|e| (e.label.unwrap_or_default(), e.value)).collect()
}

#[test]
fn other_entities_are_numbered_per_category_name() {
    let mut case = Case::new(doc(&["trường Chu Văn An, trường Lê Lợi, bệnh viện Bạch Mai"]));
    for (value, category) in [("Chu Văn An", "Trường học"), ("Lê Lợi", "Trường học"), ("Bạch Mai", "Bệnh viện")] {
        let id = add_entity(&mut case, value, EntityType::Other);
        case.set_category(id, category).unwrap();
    }

    assert_eq!(
        labels(&case),
        [
            ("Trường học #1".into(), "Chu Văn An".into()),
            ("Trường học #2".into(), "Lê Lợi".into()),
            ("Bệnh viện #1".into(), "Bạch Mai".into()),
        ]
    );
    assert_eq!(case.entities()[0].category.as_deref(), Some("Trường học"));
}

#[test]
fn an_other_entity_without_a_category_name_is_labelled_khac() {
    let mut case = Case::new(doc(&["mã XYZ"]));
    add_entity(&mut case, "XYZ", EntityType::Other);

    assert_eq!(labels(&case), [("Khác #1".into(), "XYZ".into())]);
}

#[test]
fn a_custom_label_is_used_verbatim_and_takes_no_number() {
    let mut case = Case::new(doc(&["An rồi Bình rồi Chi"]));
    add_entity(&mut case, "An", EntityType::Person);
    let binh = add_entity(&mut case, "Bình", EntityType::Person);
    add_entity(&mut case, "Chi", EntityType::Person);

    case.set_custom_label(binh, Some("Người bị hại")).unwrap();

    assert_eq!(
        labels(&case),
        [("Người #1".into(), "An".into()), ("Người bị hại".into(), "Bình".into()), ("Người #2".into(), "Chi".into())]
    );
    let plan = case.redaction_plan(&[]);
    assert!(plan.regions.iter().any(|r| r.label.as_deref() == Some("Người bị hại")));

    case.set_custom_label(binh, Some("   ")).unwrap();
    assert_eq!(labels(&case)[1].0, "Người #2", "nhãn rỗng thì quay về Nhãn tự động");
}

#[test]
fn a_custom_label_cannot_copy_another_entitys_automatic_label() {
    let mut case = Case::new(doc(&["An rồi Bình"]));
    add_entity(&mut case, "An", EntityType::Person);
    let binh = add_entity(&mut case, "Bình", EntityType::Person);

    assert!(matches!(case.set_custom_label(binh, Some("Người #1")), Err(engine::Error::DuplicateLabel(_))));
}

#[test]
fn automatic_numbers_skip_a_number_kept_by_a_custom_label() {
    let mut case = Case::new(doc(&["An rồi Bình rồi Chi"]));
    add_entity(&mut case, "An", EntityType::Person);
    let binh = add_entity(&mut case, "Bình", EntityType::Person);
    case.set_custom_label(binh, Some("Người #2")).unwrap(); // ghim số hiện tại của Bình
    add_entity(&mut case, "Chi", EntityType::Person);

    assert_eq!(
        labels(&case),
        [("Người #1".into(), "An".into()), ("Người #2".into(), "Bình".into()), ("Người #3".into(), "Chi".into())]
    );
}

#[test]
fn a_kept_entitys_custom_label_does_not_block_others() {
    let mut case = Case::new(doc(&["An rồi Bình"]));
    let an = add_entity(&mut case, "An", EntityType::Person);
    let binh = add_entity(&mut case, "Bình", EntityType::Person);
    case.set_custom_label(an, Some("Nhân chứng")).unwrap();
    case.set_kept(an, true).unwrap();

    assert!(case.set_custom_label(binh, Some("Nhân chứng")).is_ok());
}

#[test]
fn two_entities_cannot_share_a_custom_label() {
    let mut case = Case::new(doc(&["An rồi Bình"]));
    let an = add_entity(&mut case, "An", EntityType::Person);
    let binh = add_entity(&mut case, "Bình", EntityType::Person);
    case.set_custom_label(an, Some("Nhân chứng")).unwrap();

    assert!(matches!(case.set_custom_label(binh, Some("Nhân chứng")), Err(engine::Error::DuplicateLabel(_))));
}

#[test]
fn ground_truth_keeps_category_and_custom_label_and_reads_older_files() {
    let d = doc(&["trường Lê Lợi và An"]);
    let mut case = Case::new(d.clone());
    let school = add_entity(&mut case, "Lê Lợi", EntityType::Other);
    case.set_category(school, "Trường học").unwrap();
    let an = add_entity(&mut case, "An", EntityType::Person);
    case.set_custom_label(an, Some("Nhân chứng")).unwrap();

    let saved = serde_json::to_string(&case.ground_truth("x.pdf").unwrap()).unwrap();
    let reopened = Case::from_ground_truth(d, &GroundTruth::from_json(saved.as_bytes()).unwrap());
    assert_eq!(labels(&reopened), labels(&case));

    let old = r#"{"document":"x.pdf","entities":[{"entity_type":"Person","value":"An","mentions":[]}]}"#;
    assert!(GroundTruth::from_json(old.as_bytes()).is_ok(), "file cũ không có trường mới vẫn đọc được");
}
