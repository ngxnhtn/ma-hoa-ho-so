//! Nhãn của Khu vực theo cấp: "khu vực A", "xã A", "huyện A", "tỉnh A".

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
fn a_court_and_a_procuracy_of_the_same_jurisdiction_share_one_label() {
    let l = labels(&[
        "TÒA ÁN NHÂN DÂN",
        "KHU VỰC 10- HÀ NỘI",
        "Thư ký Tòa án nhân dân khu vực 10 - Hà Nội.",
        "Đại diện Viện kiểm sát nhân dân Khu Vực 10- Hà Nội tham gia.",
        "kháng cáo lên Tòa án nhân dân thành phố Hà Nội; chuyển hồ sơ cho Tòa án nhân dân khu vực 3 - Hà Nội.",
    ]);

    assert_eq!(l, [("khu vực A".into(), 3), ("khu vực B".into(), 1)]);
}

#[test]
fn a_khu_vuc_is_one_entity_with_or_without_its_province() {
    let l = labels(&[
        "Tòa án nhân dân khu vực 10 xét xử; Tòa án nhân dân khu vực 10 thành phố Hà Nội;",
        "TAND khu vực 10 - Hà Nội đã thụ lý.",
    ]);

    assert_eq!(l, [("khu vực A".into(), 3)]);
}

#[test]
fn the_level_comes_from_the_place_and_cities_inside_provinces_are_jurisdictions() {
    use common::add_entity;
    let mut case = Case::new(lines_doc(&[&["tỉnh Bắc Ninh; thành phố Thủ Đức; thành phố Đà Nẵng"]]));
    add_entity(&mut case, "tỉnh Bắc Ninh", EntityType::Jurisdiction);
    add_entity(&mut case, "thành phố Thủ Đức", EntityType::Jurisdiction);
    add_entity(&mut case, "thành phố Đà Nẵng", EntityType::Jurisdiction);

    let l: Vec<_> = case.entities().into_iter().map(|e| e.label.unwrap_or_default()).collect();
    assert_eq!(l, ["tỉnh A", "thành phố A", "tỉnh B"]);
}

#[test]
fn tp_is_thanh_pho() {
    let l = labels(&["Công an thành phố Bắc Ninh khởi tố; TAND TP Bắc Ninh xét xử"]);

    assert_eq!(l, [("thành phố A".into(), 2)]);
}

#[test]
fn each_level_has_its_own_letters_and_a_ward_with_its_district_is_the_ward() {
    let l = labels(&[
        "Công an xã Phú Minh; Tòa án nhân dân khu vực 10 - Hà Nội; Công an huyện Gia Lâm; về xã Tân Lập;",
        "VKSND khu vực 10; ở xã Phú Minh, huyện Gia Lâm.",
    ]);

    assert_eq!(
        l,
        [("xã A".into(), 2), ("khu vực A".into(), 2), ("huyện A".into(), 1), ("xã B".into(), 1)]
    );
}

#[test]
fn ground_truth_saved_with_the_old_court_type_still_opens() {
    let old = r#"{"document":"x.pdf","entities":[{"entity_type":"Court","value":"Tòa án nhân dân khu vực 10","mentions":[]},
                 {"entity_type":"Procuracy","value":"VKSND khu vực 10","mentions":[]}]}"#;

    let truth = engine::GroundTruth::from_json(old.as_bytes()).unwrap();

    assert!(truth.entities.iter().all(|e| e.entity_type == EntityType::Jurisdiction));
}

#[test]
fn a_central_city_marked_by_hand_is_provincial_even_misread_by_one_letter() {
    use common::add_entity;
    let mut case = Case::new(lines_doc(&[&["TAND TP Hà Nôl Hiện"]]));
    add_entity(&mut case, "TP Hà Nôl Hiện", EntityType::Jurisdiction);

    assert_eq!(case.entities()[0].label.as_deref(), Some("tỉnh A"));
}

#[test]
fn kv_and_a_misread_khu_vuc_are_the_same_jurisdiction() {
    let l = labels(&["Tòa án nhân dân khu vực 10 - Hà Nội; VKSND KV 10 - Hà Nội; Viện kiểm sát nhân dân kbu vực 10 – Hà Nội"]);

    assert_eq!(l, [("khu vực A".into(), 3)]);
}
