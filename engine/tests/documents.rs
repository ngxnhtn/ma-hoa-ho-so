//! Hồ sơ nhiều Tài liệu: các Tài liệu dùng chung Thực thể và Tên nhãn (văn bản
//! giả lập; tên đều là giả).

mod common;

use common::{add_entity, lines_doc};
use engine::EntityType::*;
use engine::{Case, DocumentId, LabeledEntity};

const CAO_TRANG: &[&str] = &["Bị can Nguyễn Văn An, sinh năm 1985.", "Ngày 5/3 bị can An đến nhà bị hại."];
const BAN_AN: &[&str] = &["Bị cáo Nguyễn Văn An bị xử phạt 3 năm tù.", "Bị hại là ông Trần Văn Bình."];

/// Các trang PDF của một Tài liệu chưa OCR xong.
fn blank_pages(n: usize) -> Vec<engine::PageInfo> {
    vec![engine::PageInfo { width_pt: 600.0, height_pt: 800.0, native_dpi: 300.0 }; n]
}

fn entity(case: &Case, value: &str) -> LabeledEntity {
    case.entities().into_iter().find(|e| e.value == value).expect("có Thực thể này")
}

/// Chữ các Lần nhắc của Thực thể `value` nằm trong Tài liệu `doc`.
fn mentions_in(case: &Case, doc: DocumentId, value: &str) -> Vec<String> {
    let pages = case.document_pages(doc).unwrap();
    let e = entity(case, value);
    e.mentions.into_iter().filter(|m| pages.contains(&m.first_page())).map(|m| m.text).collect()
}

#[test]
fn a_document_added_to_the_case_is_redacted_for_the_entities_it_already_has() {
    let mut case = Case::empty();
    let cao_trang = case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    add_entity(&mut case, "Nguyễn Văn An", Person);
    case.propagate();

    let ban_an = case.add_document("ban-an.pdf", lines_doc(&[BAN_AN])).unwrap();

    assert_eq!(mentions_in(&case, cao_trang, "Nguyễn Văn An"), ["Nguyễn Văn An", "An"]);
    assert_eq!(mentions_in(&case, ban_an, "Nguyễn Văn An"), ["Nguyễn Văn An"]);
    assert_eq!(entity(&case, "Nguyễn Văn An").label.as_deref(), Some("Người #1"));
}

/// (Giá trị gốc, Tên nhãn) theo thứ tự danh sách.
fn labels(case: &Case) -> Vec<(String, String)> {
    case.entities().into_iter().map(|e| (e.value, e.label.unwrap_or_default())).collect()
}

#[test]
fn an_entity_marked_in_a_later_document_is_redacted_in_earlier_ones_too() {
    let mut case = Case::empty();
    let cao_trang = case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    let ban_an = case.add_document("ban-an.pdf", lines_doc(&[BAN_AN])).unwrap();
    let in_ban_an = case.document_pages(ban_an).unwrap();
    let hit = case
        .search("Nguyễn Văn An", common::EXACT)
        .into_iter()
        .find(|r| in_ban_an.contains(&r.mention.first_page()))
        .unwrap();

    case.add_mentions(engine::Target::New { entity_type: Person, value: "Nguyễn Văn An".into() }, vec![hit.mention])
        .unwrap();
    case.propagate_after_new_entity();

    assert_eq!(mentions_in(&case, cao_trang, "Nguyễn Văn An"), ["Nguyễn Văn An", "An"]);
}

#[test]
fn a_phrase_split_across_two_documents_is_not_found() {
    let mut case = Case::empty();
    case.add_document("a.pdf", lines_doc(&[&["Người làm chứng là bà Lê Thị"]])).unwrap();
    case.add_document("b.pdf", lines_doc(&[&["Hoa ngày hôm đó vắng nhà."]])).unwrap();

    assert!(case.search("Lê Thị Hoa", common::EXACT).is_empty());
}

#[test]
fn a_document_keeps_its_place_in_the_case_while_ocr_runs() {
    let mut case = Case::empty();
    let first = case.add_document_awaiting_ocr("cao-trang.pdf", &blank_pages(1)).unwrap();
    case.add_document("ban-an.pdf", lines_doc(&[BAN_AN])).unwrap();
    add_entity(&mut case, "Nguyễn Văn An", Person);
    add_entity(&mut case, "Trần Văn Bình", Person);
    assert_eq!(case.document_pages(first).unwrap(), 0..1);
    assert_eq!(
        labels(&case)[..2],
        [("Nguyễn Văn An".into(), "Người #1".into()), ("Trần Văn Bình".into(), "Người #2".into())]
    );

    case.set_document_text(first, lines_doc(&[&["Bị hại Trần Văn Bình trình báo."]])).unwrap();

    assert_eq!(mentions_in(&case, first, "Trần Văn Bình"), ["Trần Văn Bình"]);
    assert_eq!(
        labels(&case)[..2],
        [("Trần Văn Bình".into(), "Người #1".into()), ("Nguyễn Văn An".into(), "Người #2".into())]
    );
}

#[test]
fn ocr_text_must_fit_a_document_still_waiting_for_it() {
    let mut case = Case::empty();
    let waiting = case.add_document_awaiting_ocr("a.pdf", &blank_pages(2)).unwrap();
    let done = case.add_document("b.pdf", lines_doc(&[BAN_AN])).unwrap();
    let before = case.clone();

    let one_page = || lines_doc(&[CAO_TRANG]);
    assert!(matches!(case.set_document_text(waiting, one_page()), Err(engine::Error::PageCountMismatch { .. })));
    assert!(matches!(case.set_document_text(done, one_page()), Err(engine::Error::DocumentHasText)));
    assert!(matches!(case.set_document_text(DocumentId(99), one_page()), Err(engine::Error::UnknownDocument(_))));
    assert_eq!(case, before);
}

/// (chữ, Chưa chắc) của các Lần nhắc của Thực thể `value` trong Tài liệu `doc`.
fn flagged_in(case: &Case, doc: DocumentId, value: &str) -> Vec<(String, bool)> {
    let pages = case.document_pages(doc).unwrap();
    let e = entity(case, value);
    let mentions = e.mentions.into_iter().zip(e.needs_review);
    mentions.filter(|(m, _)| pages.contains(&m.first_page())).map(|(m, flag)| (m.text, flag)).collect()
}

#[test]
fn a_given_name_belongs_to_the_person_named_in_the_same_document() {
    let mut case = Case::empty();
    let cao_trang =
        case.add_document("cao-trang.pdf", lines_doc(&[&["Bị can Nguyễn Văn Hùng.", "Hùng khai nhận."]])).unwrap();
    let ban_an = case.add_document("ban-an.pdf", lines_doc(&[&["Bị cáo Trần Mạnh Hùng.", "Hùng bỏ chạy."]])).unwrap();
    add_entity(&mut case, "Nguyễn Văn Hùng", Person);
    add_entity(&mut case, "Trần Mạnh Hùng", Person);

    case.propagate();

    let certain = |text: &str| vec![(text.to_string(), false), ("Hùng".to_string(), false)];
    assert_eq!(flagged_in(&case, cao_trang, "Nguyễn Văn Hùng"), certain("Nguyễn Văn Hùng"));
    assert_eq!(flagged_in(&case, ban_an, "Trần Mạnh Hùng"), certain("Trần Mạnh Hùng"));
}

#[test]
fn a_given_name_in_a_document_naming_no_one_could_be_anyone_in_the_case() {
    let mut case = Case::empty();
    case.add_document("cao-trang.pdf", lines_doc(&[&["Bị can Nguyễn Văn Hùng."]])).unwrap();
    case.add_document("ban-an.pdf", lines_doc(&[&["Bị cáo Trần Mạnh Hùng."]])).unwrap();
    let bien_ban = case.add_document("bien-ban.pdf", lines_doc(&[&["Hùng có mặt."]])).unwrap();
    let nguyen = add_entity(&mut case, "Nguyễn Văn Hùng", Person);
    let tran = add_entity(&mut case, "Trần Mạnh Hùng", Person);

    case.propagate();

    assert_eq!(
        flagged_in(&case, bien_ban, "Trần Mạnh Hùng"),
        [("Hùng".to_string(), true)],
        "người nhắc gần nhất trước đó"
    );
    let at = engine::MentionRef { entity: tran, index: 1 };
    assert_eq!(case.possible_owners(at).unwrap(), [nguyen, tran]);
}

#[test]
fn suggestions_come_from_one_document_and_are_then_redacted_everywhere() {
    let mut case = Case::empty();
    let cao_trang = case
        .add_document(
            "cao-trang.pdf",
            lines_doc(&[&["Bị can: Nguyễn Văn An, sinh năm 1985;", "Bị hại: Lê Thị Hoa, sinh năm 1990;"]]),
        )
        .unwrap();
    let ban_an = case.add_document("ban-an.pdf", lines_doc(&[&["Bị cáo: Nguyễn Văn An, sinh năm 1985;"]])).unwrap();

    case.suggest_and_propagate(ban_an, &[Person]).unwrap();

    let people: Vec<String> = case.entities().into_iter().map(|e| e.value).collect();
    assert_eq!(people, ["Nguyễn Văn An"], "Lê Thị Hoa chỉ có ở Tài liệu không Đề xuất");
    assert_eq!(mentions_in(&case, ban_an, "Nguyễn Văn An"), ["Nguyễn Văn An"]);
    assert_eq!(mentions_in(&case, cao_trang, "Nguyễn Văn An"), ["Nguyễn Văn An"]);
}

#[test]
fn a_document_still_waiting_for_ocr_has_nothing_to_suggest() {
    let mut case = Case::empty();
    let waiting = case.add_document_awaiting_ocr("a.pdf", &blank_pages(1)).unwrap();

    assert!(matches!(case.suggest_and_propagate(waiting, &[Person]), Err(engine::Error::NoOcrText)));
}

/// Chữ của lớp chữ Bản đã che, mỗi trang một dòng.
fn text_layer(plan: &engine::RedactionPlan) -> Vec<String> {
    let text = plan.text.as_ref().expect("có lớp chữ");
    text.pages.iter().map(|p| p.words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")).collect()
}

#[test]
fn the_redacted_output_of_a_document_has_only_its_own_pages_with_the_case_labels() {
    let mut case = Case::empty();
    case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    let ban_an = case.add_document("ban-an.pdf", lines_doc(&[BAN_AN, &["Ông Bình có mặt."]])).unwrap();
    add_entity(&mut case, "Nguyễn Văn An", Person);
    add_entity(&mut case, "Trần Văn Bình", Person);
    case.propagate();

    let plan = case.redaction_plan_for(ban_an, &[]).unwrap();

    let pages: Vec<(usize, Option<String>)> = plan.regions.iter().map(|r| (r.region.page, r.label.clone())).collect();
    let label = |n: &str| Some(format!("Người #{n}"));
    assert_eq!(pages, [(0, label("1")), (0, label("2")), (1, label("2"))]);
    assert_eq!(
        text_layer(&plan),
        ["Bị cáo Người #1 bị xử phạt 3 năm tù. Bị hại là ông Người #2", "Ông Người #2 có mặt."]
    );
}

#[test]
fn a_document_waiting_for_ocr_is_exported_without_a_text_layer() {
    let mut case = Case::empty();
    case.add_document("a.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    let waiting = case.add_document_awaiting_ocr("b.pdf", &blank_pages(1)).unwrap();
    let drawn = engine::RedactionRegion { page: 1, rect: engine::Rect { x: 10.0, y: 10.0, width: 50.0, height: 20.0 } };

    let plan = case.redaction_plan_for(waiting, &[drawn]).unwrap();

    assert_eq!(plan.regions.iter().map(|r| r.region.page).collect::<Vec<_>>(), [0]);
    assert_eq!(plan.text, None);
}

#[test]
fn a_documents_output_fingerprint_changes_only_when_its_redacted_output_would() {
    let mut case = Case::empty();
    let cao_trang = case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    let ban_an = case.add_document("ban-an.pdf", lines_doc(&[BAN_AN])).unwrap();
    let an = add_entity(&mut case, "Nguyễn Văn An", Person);
    let binh = add_entity(&mut case, "Trần Văn Bình", Person);
    let fingerprints =
        |case: &Case| [cao_trang, ban_an].map(|doc| case.redaction_plan_for(doc, &[]).unwrap().fingerprint());
    let [cao_trang_0, ban_an_0] = fingerprints(&case);
    assert_eq!(fingerprints(&case), [cao_trang_0.clone(), ban_an_0.clone()], "cùng Bản đã che, cùng dấu");

    case.set_kept(binh, true).unwrap();
    let [cao_trang_1, ban_an_1] = fingerprints(&case);
    assert_eq!(cao_trang_1, cao_trang_0, "Bình không có trong cáo trạng");
    assert_ne!(ban_an_1, ban_an_0);

    case.set_custom_label(an, Some("Bị cáo A")).unwrap();
    let [cao_trang_2, ban_an_2] = fingerprints(&case);
    assert_ne!(cao_trang_2, cao_trang_1);
    assert_ne!(ban_an_2, ban_an_1);
}

#[test]
fn the_reference_table_covers_the_whole_case_and_names_the_documents_of_each_entity() {
    let mut case = Case::empty();
    case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    case.add_document("ban-an.pdf", lines_doc(&[BAN_AN])).unwrap();
    add_entity(&mut case, "Nguyễn Văn An", Person);
    add_entity(&mut case, "Trần Văn Bình", Person);
    case.propagate();

    let table = case.reference_table("Vụ ông An");

    let rows: Vec<(&str, Vec<&str>)> =
        table.rows.iter().map(|r| (r.value.as_str(), r.documents.iter().map(String::as_str).collect())).collect();
    assert_eq!(rows, [("Nguyễn Văn An", vec!["cao-trang.pdf", "ban-an.pdf"]), ("Trần Văn Bình", vec!["ban-an.pdf"])]);
    let csv = String::from_utf8(table.to_csv()[3..].to_vec()).unwrap();
    let csv: Vec<&str> = csv.split("\r\n").collect();
    assert_eq!(
        csv[..3],
        [
            "Tên nhãn,Nhãn che,Nhãn che tự đặt,Vai trò,Giá trị gốc,Giữ lại,Số Lần nhắc,Tài liệu",
            "Người #1,Tên người,,,Nguyễn Văn An,,3,\"cao-trang.pdf; ban-an.pdf\"",
            "Người #2,Tên người,,,Trần Văn Bình,,1,ban-an.pdf",
        ]
    );
    let txt = String::from_utf8(table.to_txt()).unwrap();
    assert!(txt.starts_with("Bảng đối chiếu: Vụ ông An\r\n"), "{txt}");
    assert!(txt.contains("Người #1: Nguyễn Văn An (Tên người, 3 Lần nhắc; cao-trang.pdf, ban-an.pdf)\r\n"), "{txt}");
}

#[test]
fn removing_a_document_drops_its_mentions_and_entities_found_only_there() {
    let mut case = Case::empty();
    let cao_trang =
        case.add_document("cao-trang.pdf", lines_doc(&[&["Bị can Nguyễn Văn An và bị hại Lê Thị Hoa."]])).unwrap();
    let ban_an = case.add_document("ban-an.pdf", lines_doc(&[BAN_AN, &["Ông Bình có mặt."]])).unwrap();
    add_entity(&mut case, "Nguyễn Văn An", Person);
    add_entity(&mut case, "Lê Thị Hoa", Person);
    add_entity(&mut case, "Trần Văn Bình", Person);
    case.propagate();
    assert_eq!(labels(&case)[1], ("Lê Thị Hoa".into(), "Người #2".into()));
    let mut review = engine::Review::new(case);

    review.remove_document(cao_trang).unwrap();

    let case = review.state().case();

    assert_eq!(case.documents().iter().map(|d| (d.id, d.pages.clone())).collect::<Vec<_>>(), [(ban_an, 0..2)]);
    assert_eq!(
        labels(case),
        [("Nguyễn Văn An".into(), "Người #1".into()), ("Trần Văn Bình".into(), "Người #2".into())]
    );
    let pages = |value: &str| entity(&case, value).mentions.iter().map(|m| m.first_page()).collect::<Vec<_>>();
    assert_eq!(pages("Trần Văn Bình"), [0, 1]);
    assert_eq!(case.search("Ông Bình", common::EXACT)[0].mention.first_page(), 1);
}

#[test]
fn after_removing_a_document_the_others_keep_what_was_decided_on_them() {
    let mut case = Case::empty();
    let cao_trang = case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    let ban_an = case
        .add_document(
            "ban-an.pdf",
            lines_doc(&[&[
                "Bị cáo Nguyễn Văn Hùng, bị cáo Nguyễn Văn Hưng và bị hại Trần Mạnh Hùng.",
                "Nguyễn Văn Hung bỏ trốn.",
                "Hùng bỏ chạy.",
                "Trần Mạnh Hùng đến sau.",
            ]]),
        )
        .unwrap();
    add_entity(&mut case, "Nguyễn Văn Hùng", Person);
    add_entity(&mut case, "Nguyễn Văn Hưng", Person);
    let tran = add_entity(&mut case, "Trần Mạnh Hùng", Person);
    case.propagate();
    case.mark_reviewed(engine::MentionRef { entity: tran, index: 1 }).unwrap();
    case.remove_mention(engine::MentionRef { entity: tran, index: 2 }).unwrap();
    let decided = |case: &Case| ["Nguyễn Văn Hưng", "Trần Mạnh Hùng"].map(|v| flagged_in(case, ban_an, v));
    let before = decided(&case);
    let pair = |a: &str, b: bool| (a.to_string(), b);
    assert_eq!(before[0], [pair("Nguyễn Văn Hưng", false), pair("Nguyễn Văn Hung", true)], "OCR lệch dấu: Chưa chắc");
    assert_eq!(before[1], [pair("Trần Mạnh Hùng", false), pair("Hùng", false)], "đã xác nhận; chỗ thứ hai đã xoá");

    let mut review = engine::Review::new(case);
    review.remove_document(cao_trang).unwrap();
    review
        .change(|s| {
            s.case_mut().propagate();
            Ok(())
        })
        .unwrap();

    assert_eq!(decided(review.state().case()), before);
}

#[test]
fn ground_truth_is_only_for_a_case_of_one_document() {
    let truth = engine::GroundTruth { document: "cao-trang.pdf".into(), entities: vec![] };
    let mut two = Case::empty();
    two.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    two.add_document("ban-an.pdf", lines_doc(&[BAN_AN])).unwrap();
    let mut marking = Case::from_ground_truth(lines_doc(&[CAO_TRANG]), &truth);

    let one_document_only = |r: Result<_, engine::Error>| matches!(r, Err(engine::Error::GroundTruthNeedsOneDocument));
    assert!(one_document_only(two.ground_truth("cao-trang.pdf").map(drop)));
    assert!(one_document_only(two.load_ground_truth(&truth)));
    assert!(one_document_only(marking.add_document("ban-an.pdf", lines_doc(&[BAN_AN])).map(drop)));
    assert!(marking.ground_truth("cao-trang.pdf").is_ok());
}

fn two_documents() -> (Case, DocumentId, DocumentId) {
    let mut case = Case::empty();
    let cao_trang = case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    let ban_an = case.add_document("ban-an.pdf", lines_doc(&[BAN_AN])).unwrap();
    (case, cao_trang, ban_an)
}

#[test]
fn undo_and_redo_tell_which_documents_they_changed() {
    let (case, cao_trang, ban_an) = two_documents();
    let mut review = engine::Review::new(case);
    assert_eq!(review.undo(), None, "chưa có gì để Hoàn tác");
    review.change(|s| Ok(add_entity(s.case_mut(), "Trần Văn Bình", Person))).unwrap();
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn An", Person))).unwrap();

    assert_eq!(review.undo(), Some(vec![cao_trang, ban_an]), "An có ở cả hai");
    assert_eq!(review.undo(), Some(vec![ban_an]), "Bình chỉ có ở bản án");
    assert_eq!(review.redo(), Some(vec![ban_an]));
}

#[test]
fn a_document_whose_ocr_finished_during_review_stays_read_and_redacted_after_undo() {
    let mut case = Case::empty();
    case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    let ban_an = case.add_document_awaiting_ocr("ban-an.pdf", &blank_pages(1)).unwrap();
    let mut review = engine::Review::new(case);
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn An", Person))).unwrap();
    review
        .change(|s| {
            s.case_mut().set_person_redaction(engine::PersonRedaction::GivenName);
            Ok(())
        })
        .unwrap();

    review.set_document_text(ban_an, lines_doc(&[BAN_AN])).unwrap();
    assert!(!review.can_redo());
    review.undo();

    let case = review.state().case();
    assert!(case.has_text(ban_an), "OCR không phải một bước Hoàn tác");
    assert_eq!(
        mentions_in(case, ban_an, "Nguyễn Văn An"),
        ["Nguyễn Văn An"],
        "Che đồng loạt vào Tài liệu vừa OCR xong"
    );
}

#[test]
fn removing_a_document_forgets_undo_history_and_renumbers_hand_drawn_regions() {
    let (case, cao_trang, ban_an) = two_documents();
    let mut review = engine::Review::new(case);
    let drawn = |id: &str, page: usize| engine::ManualRegion {
        id: id.into(),
        region: engine::RedactionRegion { page, rect: engine::Rect { x: 10.0, y: 10.0, width: 50.0, height: 20.0 } },
        seal: false,
    };
    for (id, page) in [("a", 0), ("b", 1)] {
        review
            .change(|s| {
                s.add_manual_region(drawn(id, page));
                Ok(())
            })
            .unwrap();
    }

    review.remove_document(cao_trang).unwrap();

    assert_eq!(review.state().manual_regions(), [drawn("b", 0)]);
    assert!(!review.can_undo());
    assert_eq!(review.state().case().documents().iter().map(|d| d.id).collect::<Vec<_>>(), [ban_an]);
}

#[test]
fn marking_ground_truth_needs_a_case_of_one_document() {
    let (case, _, _) = two_documents();
    let mut review = engine::Review::new(case);

    assert!(matches!(review.set_marking_ground_truth(true), Err(engine::Error::GroundTruthNeedsOneDocument)));
}

#[test]
fn the_person_redaction_style_and_clearing_apply_to_every_document() {
    let (case, cao_trang, ban_an) = two_documents();
    let mut review = engine::Review::new(case);
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn An", Person))).unwrap();
    let drawn = |page| engine::ManualRegion {
        id: format!("tay-{page}"),
        region: engine::RedactionRegion { page, rect: engine::Rect { x: 10.0, y: 10.0, width: 50.0, height: 20.0 } },
        seal: false,
    };
    review
        .change(|s| {
            s.case_mut().set_person_redaction(engine::PersonRedaction::GivenName);
            s.add_manual_region(drawn(0));
            s.add_manual_region(drawn(1));
            Ok(())
        })
        .unwrap();
    let labels = |review: &engine::Review, doc| {
        let plan = review.state().redaction_plan_for(doc).unwrap();
        plan.regions.into_iter().map(|r| r.label).collect::<Vec<_>>()
    };
    assert_eq!(labels(&review, cao_trang), [Some("A".into()), None], "Che Tên gọi ở cả hai");
    assert_eq!(labels(&review, ban_an), [Some("A".into()), None]);

    review
        .change(|s| {
            s.clear();
            Ok(())
        })
        .unwrap();

    assert!(review.state().case().entities().is_empty());
    assert_eq!((labels(&review, cao_trang), labels(&review, ban_an)), (vec![], vec![]), "Xoá hết chỗ che cả Hồ sơ");
}

#[test]
fn the_output_fingerprint_does_not_depend_on_the_order_of_regions() {
    let labeled = |x: f32, label: &str| engine::LabeledRegion {
        region: engine::RedactionRegion { page: 0, rect: engine::Rect { x, y: 10.0, width: 40.0, height: 12.0 } },
        label: Some(label.into()),
        mention: None,
        color: engine::RedactionColor::Black,
    };
    let plan = |regions| engine::RedactionPlan { regions, text: None };

    let one = plan(vec![labeled(10.0, "Người #1"), labeled(80.0, "Bị cáo A")]);
    let other = plan(vec![labeled(80.0, "Bị cáo A"), labeled(10.0, "Người #1")]);

    assert_eq!(one.fingerprint(), other.fingerprint());
    assert_ne!(one.fingerprint(), plan(vec![labeled(10.0, "Người #2"), labeled(80.0, "Bị cáo A")]).fingerprint());
}

#[test]
fn undoing_a_decision_on_an_uncertain_spot_tells_its_document() {
    let mut case = Case::empty();
    case.add_document("cao-trang.pdf", lines_doc(&[CAO_TRANG])).unwrap();
    let text = lines_doc(&[&["Bị cáo Nguyễn Văn Hùng và bị hại Trần Mạnh Hùng.", "Hùng bỏ chạy."]]);
    let ban_an = case.add_document("ban-an.pdf", text).unwrap();
    add_entity(&mut case, "Nguyễn Văn Hùng", Person);
    let tran = add_entity(&mut case, "Trần Mạnh Hùng", Person);
    case.propagate();
    let mut review = engine::Review::new(case);
    let flagged = engine::MentionRef { entity: tran, index: 1 };
    assert_eq!(flagged_in(review.state().case(), ban_an, "Trần Mạnh Hùng")[1], ("Hùng".into(), true));

    review.change(|s| s.case_mut().mark_reviewed(flagged)).unwrap();

    assert_eq!(review.undo(), Some(vec![ban_an]), "Bản đã che không đổi, nhưng chỗ Chưa chắc ở bản án thì có");
}

#[test]
fn adding_a_document_keeps_the_labels_the_case_already_had() {
    let mut case = Case::empty();
    case.add_document("cao-trang.pdf", lines_doc(&[&["Bị can Nguyễn Văn An và bị hại Lê Thị Hoa."]])).unwrap();
    add_entity(&mut case, "Nguyễn Văn An", Person);
    add_entity(&mut case, "Lê Thị Hoa", Person);
    let before = labels(&case);

    case.add_document("ban-an.pdf", lines_doc(&[&["Bị cáo Trần Văn Bình và Nguyễn Văn An.", "Bị hại Lê Thị Hoa."]]))
        .unwrap();
    add_entity(&mut case, "Trần Văn Bình", Person);

    assert_eq!(labels(&case)[..2], before[..], "Bình đứng đầu bản án nhưng bản án thêm sau");
    assert_eq!(labels(&case)[2], ("Trần Văn Bình".into(), "Người #3".into()));
}

#[test]
fn letter_labels_count_people_sharing_an_initial_across_documents() {
    let mut case = Case::empty();
    case.set_person_redaction(engine::PersonRedaction::GivenName);
    case.add_document("cao-trang.pdf", lines_doc(&[&["Bị can Phạm Văn Bách."]])).unwrap();
    add_entity(&mut case, "Phạm Văn Bách", Person);
    assert_eq!(labels(&case), [("Phạm Văn Bách".into(), "B".into())]);

    case.add_document("ban-an.pdf", lines_doc(&[&["Bị hại Trần Văn Bình."]])).unwrap();
    add_entity(&mut case, "Trần Văn Bình", Person);

    assert_eq!(labels(&case), [("Phạm Văn Bách".into(), "B1".into()), ("Trần Văn Bình".into(), "B2".into())]);
}
