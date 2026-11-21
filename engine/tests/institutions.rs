//! Nhãn chữ cái cho Tòa án, Viện kiểm sát.

mod common;

use common::lines_doc;
use engine::{Case, EntityType, suggest};

fn labels(lines: &[&str]) -> Vec<(EntityType, String, usize)> {
    let mut case = Case::new(lines_doc(&[lines]));
    let s = suggest(case.text());
    case.apply_suggestions(s);
    case.entities()
        .into_iter()
        .filter(|e| matches!(e.entity_type, EntityType::Court | EntityType::Procuracy))
        .map(|e| (e.entity_type, e.label.unwrap_or_default(), e.mentions.len()))
        .collect()
}

#[test]
fn spellings_of_one_court_group_and_courts_get_letters_by_level() {
    let l = labels(&[
        "TÒA ÁN NHÂN DÂN",
        "KHU VỰC 10- HÀ NỘI",
        "Thư ký Tòa án nhân dân khu vực 10 - Hà Nội.",
        "Đại diện Viện kiểm sát nhân dân Khu Vực 10- Hà Nội tham gia.",
        "kháng cáo lên Tòa án nhân dân thành phố Hà Nội; chuyển hồ sơ cho Tòa án nhân dân khu vực 3 - Hà Nội.",
    ]);

    assert_eq!(
        l,
        [
            (EntityType::Court, "Tòa án khu vực A".into(), 2),
            (EntityType::Court, "Tòa án tỉnh A".into(), 1),
            (EntityType::Court, "Tòa án khu vực B".into(), 1),
            (EntityType::Procuracy, "VKS khu vực A".into(), 1),
        ]
    );
}

#[test]
fn a_khu_vuc_court_is_one_entity_with_or_without_its_province() {
    let l = labels(&[
        "Tòa án nhân dân khu vực 10 xét xử; Tòa án nhân dân khu vực 10 thành phố Hà Nội;",
        "TAND khu vực 10 - Hà Nội đã thụ lý.",
    ]);

    assert_eq!(l, [(EntityType::Court, "Tòa án khu vực A".into(), 3)]);
}

#[test]
fn the_level_comes_from_the_place_even_without_nhan_dan_and_for_cities_inside_provinces() {
    use common::add_entity;
    let mut case = Case::new(lines_doc(&[&[
        "Tòa án tỉnh Bắc Ninh; VKS tỉnh Bắc Ninh; Tòa án nhân dân thành phố Thủ Đức; Tòa án nhân dân thành phố Đà Nẵng",
    ]]));
    add_entity(&mut case, "Tòa án tỉnh Bắc Ninh", EntityType::Court);
    add_entity(&mut case, "VKS tỉnh Bắc Ninh", EntityType::Procuracy);
    add_entity(&mut case, "Tòa án nhân dân thành phố Thủ Đức", EntityType::Court);
    add_entity(&mut case, "Tòa án nhân dân thành phố Đà Nẵng", EntityType::Court);

    let l: Vec<_> = case.entities().into_iter().map(|e| e.label.unwrap_or_default()).collect();
    assert_eq!(l, ["Tòa án tỉnh A", "Tòa án khu vực A", "Tòa án tỉnh B", "VKS tỉnh A"]);
}

#[test]
fn tp_is_thanh_pho_and_a_trailing_capital_word_does_not_change_the_court() {
    let l = labels(&["kháng cáo lên Tòa án nhân dân thành phố Hà Nội; TAND TP Hà Nội Quyết định"]);

    assert_eq!(l, [(EntityType::Court, "Tòa án tỉnh A".into(), 2)]);
}
