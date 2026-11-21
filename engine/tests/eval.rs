//! Chấm điểm đề xuất tự động so với dữ liệu chuẩn.

use engine::{EntityType, GroundTruth, Mention, Rect, RedactionRegion, Suggestion, TruthEntity, misses, score};

fn region(page: usize, x: f32, y: f32, width: f32, height: f32) -> RedactionRegion {
    RedactionRegion { page, rect: Rect { x, y, width, height } }
}

fn mention(regions: &[RedactionRegion]) -> Mention {
    Mention { text: String::new(), spans: vec![], regions: regions.to_vec() }
}

fn truth(entities: &[(EntityType, &[&[RedactionRegion]])]) -> GroundTruth {
    GroundTruth {
        document: "x.pdf".into(),
        entities: entities
            .iter()
            .map(|(t, mentions)| TruthEntity::new(*t, "giá trị", mentions.iter().map(|m| mention(m)).collect()))
            .collect(),
    }
}

fn suggest(entity_type: EntityType, regions: &[RedactionRegion]) -> Suggestion {
    Suggestion { entity_type, category: None, mention: mention(regions) }
}

use EntityType::{Address, Person};

const NAME: RedactionRegion = RedactionRegion { page: 0, rect: Rect { x: 100.0, y: 100.0, width: 100.0, height: 10.0 } };

#[test]
fn a_truth_mention_covered_by_a_suggestion_of_the_same_type_counts_everywhere() {
    let card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Person, &[NAME])]);

    let p = card.row(Person);
    assert_eq!((p.truth_mentions, p.covered, p.covered_same_type, p.suggested, p.correct), (1, 1, 1, 1, 1));
    assert_eq!(p.recall(), Some(1.0));
    assert_eq!(p.precision(), Some(1.0));
}

#[test]
fn covering_less_than_ninety_percent_does_not_count_as_covered() {
    let most = region(0, 100.0, 100.0, 85.0, 10.0);

    let card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Person, &[most])]);

    assert_eq!(card.row(Person).covered, 0);
    assert_eq!(card.row(Person).correct, 1, "đề xuất vẫn nằm trọn trong Vùng che chuẩn");
}

#[test]
fn several_suggestions_together_can_cover_one_truth_mention() {
    let left = region(0, 95.0, 99.0, 55.0, 12.0);
    let right = region(0, 150.0, 99.0, 55.0, 12.0);

    let card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Person, &[left]), suggest(Person, &[right])]);

    assert_eq!(card.row(Person).covered, 1);
}

#[test]
fn a_suggestion_of_another_type_still_covers_but_not_with_the_right_type() {
    let card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Address, &[NAME])]);

    assert_eq!(card.row(Person).covered, 1);
    assert_eq!(card.row(Person).covered_same_type, 0);
    assert_eq!(card.row(Address).suggested, 1);
    assert_eq!(card.row(Address).correct, 1, "che đúng chỗ, chỉ sai Loại");
}

#[test]
fn a_suggestion_mostly_outside_the_truth_is_not_correct() {
    let off = region(0, 160.0, 100.0, 100.0, 10.0); // 40% nằm trong NAME

    let card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Person, &[off])]);

    assert_eq!((card.row(Person).covered, card.row(Person).correct), (0, 0));
    assert_eq!(card.row(Person).precision(), Some(0.0));
}

#[test]
fn regions_on_another_page_do_not_cover() {
    let card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Person, &[region(1, 100.0, 100.0, 100.0, 10.0)])]);

    assert_eq!(card.row(Person).covered, 0);
}

#[test]
fn a_mention_broken_across_two_lines_is_not_covered_by_its_first_line_alone() {
    let line2 = region(0, 50.0, 120.0, 100.0, 10.0);

    let card = score(&truth(&[(Person, &[&[NAME, line2]])]), &[suggest(Person, &[NAME])]);

    assert_eq!(card.row(Person).covered, 0);
}

#[test]
fn scorecards_of_several_documents_add_up_and_empty_rows_have_no_ratio() {
    let mut card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Person, &[NAME])]);
    card.merge(&score(&truth(&[(Person, &[&[NAME]]), (Address, &[&[NAME]])]), &[]));

    assert_eq!((card.row(Person).truth_mentions, card.row(Person).covered), (2, 1));
    assert_eq!(card.row(Person).recall(), Some(0.5));
    assert_eq!(card.row(Address).precision(), None, "không có đề xuất nào");
    let total = card.total();
    assert_eq!((total.truth_mentions, total.covered, total.suggested), (3, 1, 1));
    let types: Vec<_> = card.rows().map(|(t, _)| t).collect();
    assert_eq!(types, [Person, Address], "chỉ các Loại có số liệu, theo thứ tự Loại");
}

#[test]
fn each_line_of_a_mention_must_be_covered_on_its_own() {
    let long = region(0, 50.0, 100.0, 300.0, 10.0);
    let tail = region(0, 50.0, 120.0, 8.0, 10.0);

    let card = score(&truth(&[(Person, &[&[long, tail]])]), &[suggest(Person, &[long])]);

    assert_eq!(card.row(Person).covered, 0, "đuôi tên ở dòng sau bị sót");
}

#[test]
fn suggestions_count_with_the_same_margin_they_get_when_exported() {
    let word = region(0, 100.0, 100.0, 40.0, 10.0);
    let with_margin = RedactionRegion { rect: word.rect.inflated(1.0, 600.0, 800.0), ..word };

    let card = score(&truth(&[(Person, &[&[with_margin]])]), &[suggest(Person, &[word])]);

    assert_eq!(card.row(Person).covered, 1);
}

#[test]
fn misses_lists_uncovered_truth_mentions_and_whether_their_entity_was_found_elsewhere() {
    let later = region(1, 100.0, 300.0, 40.0, 10.0);
    let address = region(0, 100.0, 200.0, 200.0, 10.0);
    let off = region(0, 400.0, 500.0, 50.0, 10.0);
    let truth = truth(&[(Person, &[&[NAME], &[later]]), (Address, &[&[address]])]);
    let suggestions = [suggest(Person, &[NAME]), suggest(Person, &[off])];

    let m = misses(&truth, &suggestions);

    let missed: Vec<_> = m.missed.iter().map(|x| (x.entity_type, x.mention.regions[0], x.entity_found)).collect();
    assert_eq!(missed, [(Person, later, true), (Address, address, false)]);
    let wrong: Vec<_> = m.wrong.iter().map(|s| s.mention.regions[0]).collect();
    assert_eq!(wrong, [off]);
}
