//! Nhãn của khu vực Tòa án, Viện kiểm sát: "khu vực A", "tỉnh A".

mod common;

use common::lines_doc;
use engine::{Case, EntityType, suggest};

fn labels(lines: &[&str]) -> Vec<(String, usize)> {
    let mut case = Case::new(lines_doc(&[lines]));
    let s = suggest(case.text());
    case.apply_suggestions(s);
    case.entities()
        .into_iter()
        .filter(|e| e.entity_type == EntityType::Jurisdiction)
        .map(|e| (e.label.unwrap_or_default(), e.mentions.len()))
        .collect()
}

#[test]
fn a_court_and_a_procuracy_of_the_same_area_share_one_label() {
    let l = labels(&[
        "TÒA ÁN NHÂN DÂN",
        "KHU VỰC 10- HÀ NỘI",
        "Thư ký Tòa án nhân dân khu vực 10 - Hà Nội.",
        "Đại diện Viện kiểm sát nhân dân Khu Vực 10- Hà Nội tham gia.",
        "kháng cáo lên Tòa án nhân dân thành phố Hà Nội; chuyển hồ sơ cho Tòa án nhân dân khu vực 3 - Hà Nội.",
    ]);

    assert_eq!(l, [("khu vực A".into(), 3), ("tỉnh A".into(), 1), ("khu vực B".into(), 1)]);
}

#[test]
fn an_area_is_one_entity_with_or_without_its_province() {
    let l = labels(&[
        "Tòa án nhân dân khu vực 10 xét xử; Tòa án nhân dân khu vực 10 thành phố Hà Nội;",
        "TAND khu vực 10 - Hà Nội đã thụ lý.",
    ]);

    assert_eq!(l, [("khu vực A".into(), 3)]);
}

#[test]
fn the_level_comes_from_the_place_and_cities_inside_provinces_are_areas() {
    use common::add_entity;
    let mut case = Case::new(lines_doc(&[&["tỉnh Bắc Ninh; thành phố Thủ Đức; thành phố Đà Nẵng"]]));
    add_entity(&mut case, "tỉnh Bắc Ninh", EntityType::Jurisdiction);
    add_entity(&mut case, "thành phố Thủ Đức", EntityType::Jurisdiction);
    add_entity(&mut case, "thành phố Đà Nẵng", EntityType::Jurisdiction);

    let l: Vec<_> = case.entities().into_iter().map(|e| e.label.unwrap_or_default()).collect();
    assert_eq!(l, ["tỉnh A", "khu vực A", "tỉnh B"]);
}

#[test]
fn tp_is_thanh_pho_and_a_trailing_capital_word_does_not_change_the_area() {
    let l = labels(&["kháng cáo lên Tòa án nhân dân thành phố Hà Nội; TAND TP Hà Nội Quyết định"]);

    assert_eq!(l, [("tỉnh A".into(), 2)]);
}

#[test]
fn ground_truth_saved_with_the_old_court_type_still_opens() {
    let old = r#"{"document":"x.pdf","entities":[{"entity_type":"Court","value":"Tòa án nhân dân khu vực 10","mentions":[]},
                 {"entity_type":"Procuracy","value":"VKSND khu vực 10","mentions":[]}]}"#;

    let truth = engine::GroundTruth::from_json(old.as_bytes()).unwrap();

    assert!(truth.entities.iter().all(|e| e.entity_type == EntityType::Jurisdiction));
}

#[test]
fn a_central_city_name_misread_by_one_letter_is_still_provincial() {
    let l = labels(&["kháng cáo lên Tòa án nhân dân thành phố Hà Nội; TAND TP Hà Nôl Hiện"]);

    assert_eq!(l, [("tỉnh A".into(), 2)]);
}
