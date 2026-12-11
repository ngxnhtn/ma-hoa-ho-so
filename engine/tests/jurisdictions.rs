//! Nhãn của Khu vực theo cấp: "khu vực A", "xã A", "huyện A", "tỉnh A".

mod common;

use common::lines_doc;
use engine::{Case, EntityType, Target, suggest};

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
    let l = labels(&["Viện kiểm sát nhân dân thành phố Bắc Ninh truy tố; TAND TP Bắc Ninh xét xử"]);

    assert_eq!(l, [("thành phố A".into(), 2)]);
}

#[test]
fn each_level_has_its_own_letters() {
    let l = labels(&[
        "Tòa án nhân dân huyện Gia Lâm; Tòa án nhân dân khu vực 10 - Hà Nội; Chi cục Thi hành án dân sự quận Ba Đình;",
        "VKSND khu vực 10; Viện kiểm sát nhân dân huyện Ba Vì.",
    ]);

    assert_eq!(
        l,
        [("huyện A".into(), 1), ("khu vực A".into(), 2), ("quận A".into(), 1), ("huyện B".into(), 1)]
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

/// Các Khu vực của Hồ sơ.
fn khu_vuc(case: &Case) -> Vec<engine::LabeledEntity> {
    case.entities().into_iter().filter(|e| e.entity_type == EntityType::Jurisdiction).collect()
}

#[test]
fn the_same_place_after_any_agency_is_one_khu_vuc_even_when_marked_by_hand() {
    let mut case = Case::new(lines_doc(&[&[
        "Tòa án nhân dân huyện Gia Lâm xét xử; Công an huyện Gia Lâm khởi tố;",
        "Ủy ban nhân dân huyện Gia Lâm xác nhận; Chi cục Thuế huyện Gia Lâm thu thuế.",
    ]]));
    common::suggest_in_the_document(&mut case, &[EntityType::Jurisdiction]).unwrap();

    // Chi cục Thuế không tự nhận diện: người dùng bôi đen địa danh, chọn Khu vực.
    let id = common::add_entity(&mut case, "huyện Gia Lâm", EntityType::Jurisdiction);

    let places = khu_vuc(&case);
    assert_eq!(places.len(), 1, "{places:?}");
    assert_eq!((places[0].id, places[0].label.as_deref(), places[0].mentions.len()), (id, Some("huyện A"), 4));
}

#[test]
fn suggesting_after_marking_a_place_by_hand_joins_the_same_khu_vuc() {
    let mut case = Case::new(lines_doc(&[&["Chi cục Thuế huyện Gia Lâm thu thuế; Công an huyện Gia Lâm khởi tố."]]));
    let first: Vec<_> = case.search("huyện Gia Lâm", common::EXACT).into_iter().map(|r| r.mention).take(1).collect();
    case.add_mentions(Target::New { entity_type: EntityType::Jurisdiction, value: "huyện Gia Lâm".into() }, first).unwrap();

    common::suggest_in_the_document(&mut case, &[EntityType::Jurisdiction]).unwrap();

    let places = khu_vuc(&case);
    assert_eq!(places.len(), 1, "{places:?}");
    assert_eq!(places[0].mentions.len(), 2);
}

#[test]
fn marking_by_hand_a_place_whose_khu_vuc_is_kept_redacts_that_place_again() {
    let mut case = Case::new(lines_doc(&[&["Công an huyện Gia Lâm khởi tố; Chi cục Thuế huyện Gia Lâm thu thuế."]]));
    common::suggest_in_the_document(&mut case, &[EntityType::Jurisdiction]).unwrap();
    case.set_kept(khu_vuc(&case)[0].id, true).unwrap();

    common::add_entity(&mut case, "huyện Gia Lâm", EntityType::Jurisdiction);

    let places = khu_vuc(&case);
    assert_eq!(places.len(), 1, "{places:?}");
    assert!(!places[0].kept, "người dùng vừa chọn che nơi này: cả Khu vực bị che lại");
}
