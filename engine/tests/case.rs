//! Hồ sơ: gắn kết quả tìm vào Thực thể và đánh Nhãn.

use engine::{Case, DocumentText, EntityType, PageText, Rect, SearchOptions, Target, Word};

const EXACT: SearchOptions = SearchOptions { ignore_diacritics: false, ocr_tolerant: false };

fn doc(lines: &[&str]) -> DocumentText {
    let mut words = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let mut x = 50.0;
        for w in line.split(' ') {
            let width = 6.0 * w.chars().count() as f32;
            let bbox = Rect { x, y: 100.0 + 20.0 * i as f32, width, height: 12.0 };
            words.push(Word { text: w.to_string(), bbox, confidence: 90.0, line: i as u32 });
            x += width + 6.0;
        }
    }
    DocumentText { pages: vec![PageText { width_pt: 600.0, height_pt: 800.0, words }] }
}

fn new_entity(case: &mut Case, query: &str, entity_type: EntityType) -> engine::EntityId {
    let hits = case.search(query, EXACT).into_iter().map(|r| r.mention).collect();
    case.add_mentions(Target::New { entity_type, value: query.to_string() }, hits).unwrap()
}

fn labels(case: &Case) -> Vec<(String, String, usize)> {
    case.entities().into_iter().map(|e| (e.label, e.value, e.mentions.len())).collect()
}

#[test]
fn labels_are_numbered_per_entity_type_by_first_appearance() {
    let mut case = Case::new(doc(&[
        "Bị cáo Trương Minh Vương trú tại Xóm Minh Tiến",
        "Bị cáo Khuất Văn Thanh trú tại Thôn Phúc Hòa",
        "Vương và Thanh",
    ]));

    // Thêm theo thứ tự ngược với thứ tự xuất hiện.
    new_entity(&mut case, "Thôn Phúc Hòa", EntityType::Address);
    new_entity(&mut case, "Khuất Văn Thanh", EntityType::Person);
    new_entity(&mut case, "Trương Minh Vương", EntityType::Person);
    new_entity(&mut case, "Xóm Minh Tiến", EntityType::Address);

    assert_eq!(
        labels(&case),
        [
            ("Người #1".into(), "Trương Minh Vương".into(), 1),
            ("Người #2".into(), "Khuất Văn Thanh".into(), 1),
            ("Địa chỉ #1".into(), "Xóm Minh Tiến".into(), 1),
            ("Địa chỉ #2".into(), "Thôn Phúc Hòa".into(), 1),
        ]
    );
}

#[test]
fn search_results_can_be_added_to_an_existing_entity() {
    let mut case = Case::new(doc(&["Bị cáo Khuất Văn Thanh sinh năm 1986", "Bị cáo Thanh khai"]));
    let id = new_entity(&mut case, "Khuất Văn Thanh", EntityType::Person);

    let short: Vec<_> = case.search("Thanh", EXACT).into_iter().filter(|r| r.taken_by.is_none()).collect();
    assert_eq!(short.len(), 1, "'Thanh' trong 'Khuất Văn Thanh' đã thuộc Thực thể");
    case.add_mentions(Target::Existing(id), short.into_iter().map(|r| r.mention).collect()).unwrap();

    assert_eq!(labels(&case), [("Người #1".into(), "Khuất Văn Thanh".into(), 2)]);
}

#[test]
fn search_results_report_which_entity_already_owns_them() {
    let mut case = Case::new(doc(&["Khuất Văn Thanh và Thanh"]));
    let id = new_entity(&mut case, "Khuất Văn Thanh", EntityType::Person);

    let taken: Vec<_> = case.search("Thanh", EXACT).iter().map(|r| r.taken_by).collect();

    assert_eq!(taken, [Some(id), None]);
}

#[test]
fn mentions_already_owned_are_not_added_twice() {
    let mut case = Case::new(doc(&["Khuất Văn Thanh"]));
    let id = new_entity(&mut case, "Khuất Văn Thanh", EntityType::Person);

    let again = case.search("Khuất Văn Thanh", EXACT).into_iter().map(|r| r.mention).collect();
    case.add_mentions(Target::Existing(id), again).unwrap();

    assert_eq!(labels(&case), [("Người #1".into(), "Khuất Văn Thanh".into(), 1)]);
}

#[test]
fn removing_an_entity_renumbers_the_remaining_labels() {
    let mut case = Case::new(doc(&["An rồi Bình rồi Chi"]));
    new_entity(&mut case, "An", EntityType::Person);
    let binh = new_entity(&mut case, "Bình", EntityType::Person);
    new_entity(&mut case, "Chi", EntityType::Person);

    case.remove_entity(binh);

    let names: Vec<_> = labels(&case).into_iter().map(|(l, v, _)| format!("{l}={v}")).collect();
    assert_eq!(names, ["Người #1=An", "Người #2=Chi"]);
}

#[test]
fn adding_to_an_unknown_entity_or_with_invalid_words_is_rejected() {
    let mut case = Case::new(doc(&["An"]));
    let id = new_entity(&mut case, "An", EntityType::Person);
    let mut bogus = case.entities()[0].mentions[0].clone();
    bogus.spans[0].word = 99;

    assert!(case.add_mentions(Target::Existing(id), vec![bogus]).is_err());
    case.remove_entity(id);
    assert!(case.add_mentions(Target::Existing(id), vec![]).is_err());
}

#[test]
fn entity_types_use_the_glossary_label_prefixes() {
    let prefixes: Vec<_> = EntityType::ALL.iter().map(|t| t.label_prefix()).collect();
    assert_eq!(
        prefixes,
        ["Người", "Địa chỉ", "Giấy tờ", "Ngày sinh", "Liên lạc", "Biển số", "Tài khoản", "Tổ chức"]
    );
}
