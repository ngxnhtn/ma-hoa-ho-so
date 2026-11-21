//! Chấm điểm đề xuất tự động so với dữ liệu chuẩn.

use engine::{EntityType, GroundTruth, Mention, Rect, RedactionRegion, Suggestion, TruthEntity, score};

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
            .map(|(t, mentions)| TruthEntity {
                entity_type: *t,
                value: "giá trị".into(),
                mentions: mentions.iter().map(|m| mention(m)).collect(),
            })
            .collect(),
    }
}

fn suggest(entity_type: EntityType, regions: &[RedactionRegion]) -> Suggestion {
    Suggestion { entity_type, mention: mention(regions) }
}

use EntityType::{Address, Person};

const NAME: RedactionRegion = RedactionRegion { page: 0, rect: Rect { x: 100.0, y: 100.0, width: 100.0, height: 10.0 } };

#[test]
fn a_truth_mention_covered_by_a_suggestion_of_the_same_type_counts_everywhere() {
    let card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Person, &[NAME])]);

    let p = card.row(Person);
    assert_eq!((p.truth, p.covered, p.covered_same_type, p.predicted, p.correct), (1, 1, 1, 1, 1));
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
    assert_eq!(card.row(Address).predicted, 1);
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
fn a_mention_broken_across_two_lines_needs_both_lines_covered() {
    let line2 = region(0, 50.0, 120.0, 100.0, 10.0);

    let card = score(&truth(&[(Person, &[&[NAME, line2]])]), &[suggest(Person, &[NAME])]);

    assert_eq!(card.row(Person).covered, 0);
}

#[test]
fn scorecards_of_several_documents_add_up_and_empty_rows_have_no_ratio() {
    let mut card = score(&truth(&[(Person, &[&[NAME]])]), &[suggest(Person, &[NAME])]);
    card.merge(&score(&truth(&[(Person, &[&[NAME]]), (Address, &[&[NAME]])]), &[]));

    assert_eq!((card.row(Person).truth, card.row(Person).covered), (2, 1));
    assert_eq!(card.row(Person).recall(), Some(0.5));
    assert_eq!(card.row(Address).precision(), None, "không có đề xuất nào");
    let total = card.total();
    assert_eq!((total.truth, total.covered, total.predicted), (3, 1, 1));
    let types: Vec<_> = card.rows().map(|(t, _)| t).collect();
    assert_eq!(types, [Person, Address], "chỉ các Loại có số liệu, theo thứ tự Loại");
}
