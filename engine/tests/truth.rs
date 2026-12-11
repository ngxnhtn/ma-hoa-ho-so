//! Hồ sơ ↔ dữ liệu chuẩn, và các thao tác đánh dấu cần cho nó.

mod common;

use common::{EXACT, add_entity, lines_doc};
use engine::{Case, DocumentText, EntityType, GroundTruth, MentionRef, Rect, RedactionRegion, Target};

fn doc(lines: &[&str]) -> DocumentText {
    lines_doc(&[lines])
}

/// Vùng che vẽ tay phủ từ thứ `word` của dòng `line` (bố cục của `lines_doc`).
fn over_word(d: &DocumentText, line: u32, word_in_line: usize) -> RedactionRegion {
    let w = d.pages[0].words.iter().filter(|w| w.line == line).nth(word_in_line).unwrap();
    RedactionRegion { page: 0, rect: w.bbox }
}

fn summary(case: &Case) -> Vec<(String, String, usize)> {
    case.entities().into_iter().map(|e| (e.label.unwrap_or_default(), e.value, e.mentions.len())).collect()
}

#[test]
fn a_hand_drawn_region_can_be_attached_to_a_new_entity() {
    let d = doc(&["Công an thành phố LIA Nội xét xử"]);
    let lia = over_word(&d, 0, 4);
    let mut case = Case::new(d);

    let target = Target::New { entity_type: EntityType::Address, value: "Hà Nội".into() };
    case.add_region(target, lia).unwrap();

    let e = &case.entities()[0];
    assert_eq!((e.label.as_deref(), e.mentions[0].regions.as_slice()), (Some("Địa chỉ #1"), &[lia][..]));
    assert_eq!(e.mentions[0].text, "LIA", "chữ OCR nằm dưới Vùng che, để người Duyệt nhận ra");
    let plan = case.redaction_plan(&[]);
    assert_eq!(plan.regions[0].label.as_deref(), Some("Địa chỉ #1"));
    let words: Vec<_> = plan.text.unwrap().pages[0].words.iter().map(|w| w.text.clone()).collect();
    assert!(!words.contains(&"LIA".to_string()), "{words:?}");
    assert!(words.contains(&"Địa chỉ #1".to_string()), "lớp chữ có Nhãn: {words:?}");
}

#[test]
fn hand_drawn_mentions_take_their_place_in_reading_order_for_numbering() {
    let d = doc(&["Bị cáo X1ên khai", "Bị cáo Bình khai"]);
    let garbled = over_word(&d, 0, 2);
    let mut case = Case::new(d);
    add_entity(&mut case, "Bình", EntityType::Person);

    case.add_region(Target::New { entity_type: EntityType::Person, value: "Xuyên".into() }, garbled).unwrap();

    assert_eq!(
        summary(&case),
        [("Người #1".into(), "Xuyên".into(), 1), ("Người #2".into(), "Bình".into(), 1)]
    );
}

#[test]
fn search_results_under_a_hand_drawn_mention_are_reported_as_taken() {
    let d = doc(&["bị cáo Thành khai"]);
    let thanh = over_word(&d, 0, 2);
    let mut case = Case::new(d);
    let id = case.add_region(Target::New { entity_type: EntityType::Person, value: "Thành".into() }, thanh).unwrap();

    let taken: Vec<_> = case.search("Thành", EXACT).iter().map(|r| r.taken_by).collect();

    assert_eq!(taken, [Some(id)]);
}

#[test]
fn a_single_mention_can_be_removed_and_the_last_one_removes_the_entity() {
    let mut case = Case::new(doc(&["Thành và Thành"]));
    let id = add_entity(&mut case, "Thành", EntityType::Person);

    case.remove_mention(MentionRef { entity: id, index: 1 }).unwrap();
    assert_eq!(summary(&case), [("Người #1".into(), "Thành".into(), 1)]);

    case.remove_mention(MentionRef { entity: id, index: 0 }).unwrap();
    assert!(case.entities().is_empty());
    assert!(case.remove_mention(MentionRef { entity: id, index: 0 }).is_err());
}

#[test]
fn every_labeled_region_in_the_plan_says_which_mention_it_belongs_to() {
    let mut case = Case::new(doc(&["Thành và Thành"]));
    let id = add_entity(&mut case, "Thành", EntityType::Person);
    let manual = RedactionRegion { page: 0, rect: Rect { x: 1.0, y: 1.0, width: 5.0, height: 5.0 } };

    let plan = case.redaction_plan(&[manual]);

    let owners: Vec<_> = plan.regions.iter().map(|r| r.mention).collect();
    assert_eq!(owners, [Some(MentionRef { entity: id, index: 0 }), Some(MentionRef { entity: id, index: 1 }), None]);
}

#[test]
fn a_case_saved_as_ground_truth_reopens_with_the_same_entities() {
    let d = doc(&["Bị cáo Khuất Văn Thanh trú tại LIA Nội", "Thanh khai"]);
    let lia = over_word(&d, 0, 7);
    let mut case = Case::new(d.clone());
    let id = add_entity(&mut case, "Khuất Văn Thanh", EntityType::Person);
    let short = case.search("Thanh", EXACT).into_iter().filter(|r| r.taken_by.is_none()).map(|r| r.mention);
    case.add_mentions(Target::Existing(id), short.collect()).unwrap();
    case.add_region(Target::New { entity_type: EntityType::Address, value: "Hà Nội".into() }, lia).unwrap();

    let saved = serde_json::to_string(&case.ground_truth("ban-an.pdf").unwrap()).unwrap();
    let truth: GroundTruth = serde_json::from_str(&saved).unwrap();
    let reopened = Case::from_ground_truth(d, &truth);

    assert_eq!(truth.document, "ban-an.pdf");
    assert_eq!(reopened.entities().len(), 2);
    for (a, b) in reopened.entities().iter().zip(case.entities()) {
        assert_eq!((&a.label, &a.value, &a.entity_type, &a.mentions), (&b.label, &b.value, &b.entity_type, &b.mentions));
    }
}

#[test]
fn ground_truth_whose_ocr_words_no_longer_match_keeps_its_regions() {
    let d = doc(&["bị cáo Thành khai"]);
    let mut case = Case::new(d);
    add_entity(&mut case, "Thành", EntityType::Person);
    let mut truth = case.ground_truth("x.pdf").unwrap();
    truth.entities[0].mentions[0].spans[0].word = 99; // OCR đã đổi

    let reopened = Case::from_ground_truth(doc(&["bị cáo Thành khai"]), &truth);

    let m = &reopened.entities()[0].mentions[0];
    assert!(m.spans.is_empty());
    assert_eq!(m.regions, truth.entities[0].mentions[0].regions);
}

#[test]
fn a_hand_drawn_region_grazing_the_next_line_does_not_claim_its_words() {
    let d = doc(&["bị cáo Xuyên khai", "bị cáo Bình khai"]);
    let mut grazing = over_word(&d, 0, 2);
    grazing.rect.height += 9.0; // lấn 1pt sang dòng dưới (dòng cách 20pt, chữ cao 12pt)
    let mut case = Case::new(d);
    case.add_region(Target::New { entity_type: EntityType::Person, value: "Xuyên".into() }, grazing).unwrap();

    let taken: Vec<_> = case.search("Bình", EXACT).iter().map(|r| r.taken_by).collect();

    assert_eq!(taken, [None]);
}

#[test]
fn adding_only_mentions_that_are_already_taken_is_an_error_not_a_phantom_entity() {
    let mut case = Case::new(doc(&["bị cáo Thành khai"]));
    add_entity(&mut case, "Thành", EntityType::Person);
    let again: Vec<_> = case.search("Thành", EXACT).into_iter().map(|r| r.mention).collect();

    let result = case.add_mentions(Target::New { entity_type: EntityType::Person, value: "Thành".into() }, again);

    assert!(matches!(result, Err(engine::Error::NothingToAdd)), "{result:?}");
    assert_eq!(case.entities().len(), 1);
}

#[test]
fn reopening_ground_truth_drops_mentions_on_missing_pages_and_empty_entities() {
    let d = doc(&["bị cáo Thành khai"]);
    let mut case = Case::new(d.clone());
    add_entity(&mut case, "Thành", EntityType::Person);
    let mut truth = case.ground_truth("x.pdf").unwrap();
    let mut stray = truth.entities[0].mentions[0].clone();
    stray.spans.clear();
    stray.regions[0].page = 7;
    truth.entities[0].mentions.push(stray);
    truth.entities.push(engine::TruthEntity::new(EntityType::Address, "rỗng", vec![]));

    let reopened = Case::from_ground_truth(d, &truth);

    let e = reopened.entities();
    assert_eq!((e.len(), e[0].mentions.len()), (1, 1));
    reopened.redaction_plan(&[]); // không được panic
}

#[test]
fn ground_truth_values_to_check_include_every_mention_text() {
    let mut case = Case::new(doc(&["Bị cáo Khuất Văn Thanh", "Thanh khai"]));
    let id = add_entity(&mut case, "Khuất Văn Thanh", EntityType::Person);
    let short = case.search("Thanh", EXACT).into_iter().filter(|r| r.taken_by.is_none()).map(|r| r.mention);
    case.add_mentions(Target::Existing(id), short.collect()).unwrap();

    let values = case.ground_truth("x.pdf").unwrap().values();

    assert_eq!(values, ["Khuất Văn Thanh", "Thanh"]);
}

#[test]
fn hand_drawn_truth_is_clipped_to_the_ocr_words_under_it_for_scoring() {
    let d = doc(&["Công an thành phố LIA Nội xét xử"]);
    let lia = over_word(&d, 0, 4);
    let mut drawn = lia;
    drawn.rect = drawn.rect.inflated(4.0, 600.0, 800.0); // vẽ rộng tay
    let mut case = Case::new(d.clone());
    case.add_region(Target::New { entity_type: EntityType::Address, value: "Hà Nội".into() }, drawn).unwrap();

    let clipped = case.ground_truth("x.pdf").unwrap().clipped_to_words(&d);

    assert_eq!(clipped.entities[0].mentions[0].regions, [lia]);
}

#[test]
fn ground_truth_with_a_removed_nhan_che_is_refused_with_a_clear_message() {
    for old in ["BirthDate", "Contact", "LicensePlate", "BankAccount"] {
        let json = format!(r#"{{"document":"x.pdf","entities":[{{"entity_type":"{old}","value":"1990","mentions":[]}}]}}"#);

        let err = GroundTruth::from_json(json.as_bytes()).unwrap_err().to_string();

        assert!(err.contains("Nhãn che cũ") && err.contains("làm lại"), "{old}: {err}");
    }
}

#[test]
fn ground_truth_marking_frame_engine_or_imei_numbers_as_khac_is_refused_as_old() {
    // Hướng dẫn cũ bảo đánh dấu các số này vào Khác; giờ chúng là Giấy tờ.
    for old in ["Số khung", "Số máy", "IMEI"] {
        let json = format!(
            r#"{{"document":"x.pdf","entities":[{{"entity_type":"Other","category":"{old}","value":"RLHJA3907","mentions":[]}}]}}"#
        );

        let err = GroundTruth::from_json(json.as_bytes()).unwrap_err().to_string();

        assert!(err.contains("Nhãn che cũ") && err.contains(old), "{old}: {err}");
    }
}

#[test]
fn ground_truth_with_only_current_nhan_che_still_opens() {
    let json = r#"{"document":"x.pdf","entities":[{"entity_type":"IdNumber","value":"0912345678","mentions":[]}]}"#;

    let truth = GroundTruth::from_json(json.as_bytes()).unwrap();

    assert_eq!(truth.entities[0].entity_type, EntityType::IdNumber);
}
