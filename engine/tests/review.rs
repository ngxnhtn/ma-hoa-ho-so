//! Duyệt một Hồ sơ: Vùng che vẽ tay, Hoàn tác (Undo) và Làm lại (Redo) các
//! thao tác Duyệt.

mod common;

use common::{EXACT, add_entity, lines_doc, region};
use engine::EntityType::*;
use engine::{Case, DocumentId, EntityId, GroundTruth, ManualRegion, MentionRef, Review, ReviewState, Target};

const TEXT: &[&str] = &[
    "Thẩm phán: Ông Nguyễn Văn An; Thư ký: Bà Lê Thị Hoa;",
    "Bị cáo Nguyễn Văn Hùng gặp bị hại Trần Mạnh Hùng.",
    "Hùng bỏ chạy, Hùng ngã.",
];

/// Hồ sơ vừa OCR xong, chưa có Thực thể nào.
fn opened() -> Review {
    Review::new(Case::new(lines_doc(&[TEXT])))
}

/// Hồ sơ một Tài liệu (một trang) đang chờ OCR.
fn awaiting_ocr() -> (Review, DocumentId) {
    let mut review = Review::new(Case::empty());
    let page = engine::PageInfo { width_pt: 600.0, height_pt: 800.0, native_dpi: 300.0 };
    let doc = review.add_document_awaiting_ocr("ban-an.pdf", &[page]).unwrap();
    (review, doc)
}

/// Vùng che vẽ tay trên trang đầu, ở chỗ trống dưới các dòng chữ.
fn drawn(id: &str, x: f32) -> ManualRegion {
    ManualRegion { id: id.into(), region: region(0, (x, 300.0, 40.0, 12.0)), seal: false }
}

/// Vùng che vẽ tay mang Nhãn che Con dấu, chữ ký.
fn seal(region: ManualRegion) -> ManualRegion {
    ManualRegion { seal: true, ..region }
}

/// Vẽ tay một Vùng che (một bước Hoàn tác).
fn draw(review: &mut Review, id: &str, x: f32) {
    review
        .change(|s| {
            s.add_manual_region(drawn(id, x));
            Ok(())
        })
        .unwrap();
}

fn case(review: &Review) -> &Case {
    review.state().case()
}

fn id_of(review: &Review, value: &str) -> EntityId {
    id_of_in(case(review), value)
}

fn id_of_in(case: &Case, value: &str) -> EntityId {
    case.entities().into_iter().find(|e| e.value == value).unwrap_or_else(|| panic!("không có {value}")).id
}

/// Làm một thao tác Duyệt, rồi kiểm tra Hoàn tác trả về đúng trạng thái trước
/// và Làm lại trả về đúng trạng thái sau thao tác.
fn act(review: &mut Review, what: &str, action: impl FnOnce(&mut ReviewState) -> engine::Result<()>) {
    let before = review.state().clone();
    review.change(action).unwrap_or_else(|e| panic!("{what}: {e}"));
    let after = review.state().clone();
    assert_ne!(after, before, "{what}: thao tác phải đổi gì đó");

    assert!(review.undo().is_some(), "{what}: Hoàn tác được");
    assert_eq!(review.state(), &before, "{what}: Hoàn tác trả về đúng như trước");
    assert!(review.redo().is_some(), "{what}: Làm lại được");
    assert_eq!(review.state(), &after, "{what}: Làm lại trả về đúng như sau");
}

#[test]
fn every_review_action_can_be_undone_and_redone_exactly() {
    let mut review = opened();
    let start = review.state().clone();

    act(&mut review, "thêm Thực thể", |s| {
        add_entity(s.case_mut(), "Nguyễn Văn Hùng", Person);
        add_entity(s.case_mut(), "Trần Mạnh Hùng", Person);
        Ok(())
    });
    let nguyen = id_of(&review, "Nguyễn Văn Hùng");
    act(&mut review, "thêm Lần nhắc vào Thực thể có sẵn", |s| {
        let case = s.case_mut();
        let lone = case.search("Hùng", EXACT).into_iter().find(|r| r.taken_by.is_none()).expect("chữ Hùng đứng một mình");
        case.add_mentions(Target::Existing(nguyen), vec![lone.mention]).map(drop)
    });
    act(&mut review, "Đề xuất", |s| {
        common::suggest_in_the_document(s.case_mut(), &[Person])
    });
    let flagged = case(&review)
        .entities()
        .into_iter()
        .find_map(|e| Some(MentionRef { entity: e.id, index: e.needs_review.iter().position(|&f| f)? }))
        .expect("Che đồng loạt gắn cờ Chưa chắc cho chữ Hùng đứng một mình");
    let other = *case(&review)
        .possible_owners(flagged)
        .unwrap()
        .iter()
        .find(|id| **id != flagged.entity)
        .expect("chữ Hùng có thể là người kia");
    act(&mut review, "chuyển Lần nhắc Chưa chắc sang người kia", |s| s.case_mut().move_mention(flagged, other));

    let tran = id_of(&review, "Trần Mạnh Hùng");
    act(&mut review, "gộp", |s| s.case_mut().merge(tran, nguyen));
    act(&mut review, "tách", |s| s.case_mut().split(nguyen, &[1]).map(drop));
    act(&mut review, "sửa Loại, Tên loại, Nhãn tuỳ chỉnh", |s| {
        s.case_mut().edit_entity(nguyen, Other, Some("Bị cáo"), Some("Bị cáo A"))
    });
    let an = id_of(&review, "Nguyễn Văn An");
    act(&mut review, "Giữ lại", |s| s.case_mut().set_kept(an, true));
    act(&mut review, "xoá Lần nhắc", |s| s.case_mut().remove_mention(MentionRef { entity: nguyen, index: 0 }));
    let hoa = id_of(&review, "Lê Thị Hoa");
    act(&mut review, "xoá Thực thể", |s| {
        s.case_mut().remove_entity(hoa);
        Ok(())
    });

    act(&mut review, "vẽ Vùng che", |s| {
        s.add_manual_region(drawn("a", 50.0));
        s.add_manual_region(drawn("b", 200.0));
        Ok(())
    });
    act(&mut review, "kéo Vùng che", |s| {
        s.update_manual_region(drawn("a", 120.0));
        Ok(())
    });
    act(&mut review, "xoá Vùng che", |s| {
        s.remove_manual_region("b");
        Ok(())
    });
    act(&mut review, "gắn Vùng che vào Thực thể", |s| {
        let region = s.take_manual_region("a")?;
        s.case_mut().add_region(Target::New { entity_type: Person, value: "Hùng".into() }, region).map(drop)
    });
    // Nhãn tự động của các Người (không kể Nhãn tuỳ chỉnh).
    let people = |r: &Review| -> Vec<String> {
        let people = case(r).entities().into_iter().filter(|e| e.entity_type == Person && e.custom_label.is_none());
        people.filter_map(|e| e.label).collect()
    };
    assert!(!people(&review).is_empty() && people(&review).iter().all(|l| l.starts_with("Người #")), "{:?}", people(&review));
    act(&mut review, "đổi cách che Người", |s| {
        s.case_mut().set_person_redaction(engine::PersonRedaction::GivenName);
        Ok(())
    });
    assert!(people(&review).iter().all(|l| !l.starts_with("Người")), "Che Tên gọi: Nhãn chữ cái {:?}", people(&review));
    act(&mut review, "mở dữ liệu chuẩn", |s| {
        s.case_mut().load_ground_truth(&GroundTruth { document: "x".into(), entities: vec![] })
    });

    let mut steps = 0;
    while review.undo().is_some() {
        steps += 1;
    }
    assert_eq!(steps, 16, "mỗi thao tác là đúng một bước");
    assert_eq!(review.state(), &start, "Hoàn tác hết thì về Hồ sơ lúc mới mở");
}

#[test]
fn a_new_action_after_undo_drops_what_could_be_redone() {
    let mut review = opened();
    draw(&mut review, "a", 50.0);
    review.undo();

    draw(&mut review, "b", 200.0);

    assert!(review.redo().is_none(), "không còn gì để Làm lại");
    assert_eq!(review.state().manual_regions(), [drawn("b", 200.0)]);
}

#[test]
fn a_failed_action_leaves_no_trace_and_is_not_a_step() {
    let mut review = opened();
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn An", Person))).unwrap();
    let an = id_of(&review, "Nguyễn Văn An");
    review.change(|s| s.case_mut().set_custom_label(an, Some("Thẩm phán"))).unwrap();
    let before = review.state().clone();

    let failed = review.change(|s| {
        s.add_manual_region(drawn("a", 50.0));
        add_entity(s.case_mut(), "Lê Thị Hoa", Person);
        let hoa = id_of_in(s.case(), "Lê Thị Hoa");
        s.case_mut().set_custom_label(hoa, Some("Thẩm phán"))
    });

    assert!(failed.is_err(), "Nhãn tuỳ chỉnh trùng thì báo lỗi");
    assert_eq!(review.state(), &before, "phần đã làm trước khi lỗi cũng bị bỏ");
    assert!(review.undo().is_some());
    assert_eq!(case(&review).entities()[0].custom_label, None, "bước Hoàn tác gần nhất là bước đặt Nhãn, không phải bước lỗi");
}

#[test]
fn an_action_that_changes_nothing_is_not_a_step() {
    let mut review = opened();
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn An", Person))).unwrap();
    let an = id_of(&review, "Nguyễn Văn An");

    review.change(|s| s.case_mut().set_kept(an, false)).unwrap();
    review.change(|s| {
        s.update_manual_region(drawn("không có", 50.0));
        Ok(())
    })
    .unwrap();

    assert!(review.undo().is_some());
    assert!(review.undo().is_none(), "chỉ có một bước: thêm Thực thể");
}

#[test]
fn regions_drawn_while_ocr_runs_can_be_undone_once_it_has_finished() {
    let (mut review, doc) = awaiting_ocr();
    draw(&mut review, "a", 50.0);
    review.set_document_text(doc, lines_doc(&[TEXT])).unwrap();
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn An", Person))).unwrap();

    assert!(review.undo().is_some());
    assert!(review.undo().is_some(), "Hoàn tác được cả Vùng che vẽ trước khi OCR xong");

    assert_eq!(review.state().manual_regions(), []);
    let case_after = case(&review);
    let kept_ocr = case_after.entities().is_empty() && case_after.has_text(doc);
    assert!(kept_ocr, "vẫn còn văn bản OCR, chỉ bỏ các bước đã làm");
    assert!(review.redo().is_some() && review.redo().is_some());
    assert_eq!(review.state().manual_regions(), [drawn("a", 50.0)]);
    assert_eq!(case(&review).entities().len(), 1);
}

#[test]
fn only_the_latest_200_steps_are_kept() {
    let mut review = opened();
    for i in 0..=200 {
        draw(&mut review, &i.to_string(), 50.0);
    }

    let mut steps = 0;
    while review.undo().is_some() {
        steps += 1;
    }

    assert_eq!(steps, 200);
    assert_eq!(review.state().manual_regions(), [drawn("0", 50.0)], "bước cũ nhất không Hoàn tác được nữa");
}

#[test]
fn the_redacted_output_covers_hand_drawn_regions_before_and_after_ocr() {
    let (mut review, doc) = awaiting_ocr();
    draw(&mut review, "a", 50.0);
    let plan = |review: &Review| review.state().redaction_plan_for(doc).unwrap();
    let covered = |review: &Review| plan(review).regions.into_iter().map(|r| r.region).collect::<Vec<_>>();
    assert_eq!(covered(&review), [drawn("a", 50.0).region], "OCR chưa xong (hay thất bại): chỉ có Vùng che vẽ tay");
    assert_eq!(plan(&review).text, None, "chưa có lớp chữ");

    review.set_document_text(doc, lines_doc(&[TEXT])).unwrap();
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn An", Person))).unwrap();
    draw(&mut review, "b", 200.0);

    let regions = covered(&review);
    assert_eq!(regions.len(), 3, "Vùng che của Thực thể và hai Vùng che vẽ tay: {regions:?}");
    assert!(regions.contains(&drawn("a", 50.0).region) && regions.contains(&drawn("b", 200.0).region));
}

/// Chữ của lớp chữ Bản đã che trên trang đầu.
fn text_layer_words(review: &Review) -> Vec<String> {
    let text = review.state().redaction_plan().text.expect("OCR đã xong");
    text.pages[0].words.iter().map(|w| w.text.clone()).collect()
}

#[test]
fn a_hand_drawn_region_is_unlabeled_until_marked_con_dau_chu_ky() {
    let mut review = opened();
    // Đè lên "Thẩm phán:" ở đầu dòng 1.
    let over_words = ManualRegion { id: "a".into(), region: region(0, (45.0, 98.0, 70.0, 16.0)), seal: false };
    review.change(|s| Ok(s.add_manual_region(over_words.clone()))).unwrap();
    assert_eq!(review.state().redaction_plan().regions[0].label, None, "mặc định là ô đen không chữ");
    assert_eq!(text_layer_words(&review)[0], "Ông", "Vùng che thường bỏ chữ bên dưới khỏi lớp chữ");

    act(&mut review, "gắn Con dấu, chữ ký", |s| Ok(s.update_manual_region(seal(over_words.clone()))));

    let plan = review.state().redaction_plan();
    assert_eq!(plan.regions[0].label.as_deref(), Some("Con dấu, chữ ký"));
    assert!(plan.regions[0].is_seal());
    let words = text_layer_words(&review);
    assert_eq!(words[..2], ["Thẩm", "phán:"], "Vùng con dấu không in nhãn và giữ chữ OCR bên dưới: {words:?}");
    assert!(!words.iter().any(|w| w == "Con dấu, chữ ký"));

    act(&mut review, "bỏ Con dấu, chữ ký", |s| Ok(s.update_manual_region(over_words.clone())));

    assert_eq!(review.state().redaction_plan().regions[0].label, None, "lại là ô đen không chữ");
    assert_eq!(text_layer_words(&review)[0], "Ông", "chữ dưới Vùng che lại bị bỏ khỏi lớp chữ");
}

#[test]
fn a_seal_region_adds_no_label_to_the_text_layer() {
    let mut review = opened();
    let before = text_layer_words(&review);
    // Chữ ký là hình: OCR không đọc ra chữ nào ở chỗ này (dưới các dòng chữ).
    review.change(|s| Ok(s.add_manual_region(seal(drawn("a", 50.0))))).unwrap();

    let words = text_layer_words(&review);
    assert_eq!(words, before, "Vùng con dấu không chèn chữ Con dấu, chữ ký vào lớp chữ");
    assert!(!words.iter().any(|w| w == "Con dấu, chữ ký"));
}

#[test]
fn a_seal_region_is_not_widened_for_a_label() {
    let (mut review, doc) = awaiting_ocr();
    let marked = seal(drawn("a", 50.0));
    review.change(|s| Ok(s.add_manual_region(marked.clone()))).unwrap();

    let plan = review.state().redaction_plan_for(doc).unwrap();
    assert_eq!(plan.regions[0].region, marked.region, "Vùng con dấu không nới cho vừa chữ nhãn");
    assert!(plan.regions[0].is_seal());
    assert_eq!(plan.regions[0].label.as_deref(), Some("Con dấu, chữ ký"));
}

#[test]
fn an_export_made_before_red_ink_removal_still_matches_the_same_review() {
    let mut review = opened();
    let doc = case(&review).documents()[0].id;
    // Vùng đủ rộng cho chữ nhãn nên cách cũ và cách mới cùng một hình chữ nhật;
    // chỉ lớp chữ khác: cách cũ thêm từ "Con dấu, chữ ký" vào cuối.
    let marked = seal(ManualRegion { id: "a".into(), region: region(0, (50.0, 300.0, 200.0, 40.0)), seal: true });
    review.change(|s| Ok(s.add_manual_region(marked))).unwrap();

    let current = review.state().redaction_plan_for(doc).unwrap();
    let mut old_text = current.text.clone().expect("có lớp chữ");
    let last_line = old_text.pages[0].words.last().map_or(0, |w| w.line);
    old_text.pages[0].words.push(engine::Word {
        text: "Con dấu, chữ ký".into(),
        bbox: current.regions[0].region.rect,
        confidence: 100.0,
        line: last_line,
    });
    let old = engine::RedactionPlan { regions: current.regions.clone(), text: Some(old_text) };
    let stored = old.fingerprint();

    assert_ne!(stored, current.fingerprint());
    assert!(review.state().matches_export_for(doc, &stored), "không báo 'đã sửa sau lần xuất' oan");
    assert!(review.state().matches_legacy_seal_export(doc, &stored));
    assert!(!review.state().matches_export_for(doc, "không-phải-vân-tay"));
}

/// Con dấu tìm thấy trên trang đầu, ở chỗ trống dưới các dòng chữ.
fn seal_at(x: f32) -> engine::RedactionRegion {
    region(0, (x, 400.0, 120.0, 120.0))
}

fn seals(review: &Review) -> Vec<engine::RedactionRegion> {
    review.state().manual_regions().iter().filter(|r| r.seal).map(|r| r.region).collect()
}

#[test]
fn a_seal_found_on_the_page_becomes_a_con_dau_chu_ky_region_that_can_be_undone() {
    let mut review = opened();

    act(&mut review, "Đề xuất con dấu", |s| Ok(s.suggest_seals(vec![seal_at(300.0)])));

    assert_eq!(seals(&review), [seal_at(300.0)]);
    let plan = review.state().redaction_plan();
    assert_eq!(plan.regions.last().unwrap().label.as_deref(), Some("Con dấu, chữ ký"));
}

#[test]
fn a_seal_already_mostly_covered_by_a_region_is_not_suggested_again() {
    let mut review = opened();
    // Người dùng đã vẽ tay lên con dấu, rộng hơn một chút.
    let drawn = ManualRegion { id: "tay".into(), region: region(0, (290.0, 395.0, 140.0, 130.0)), seal: false };
    review.change(|s| Ok(s.add_manual_region(drawn.clone()))).unwrap();

    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0), seal_at(100.0)]))).unwrap();

    assert_eq!(seals(&review), [seal_at(100.0)], "chỉ con dấu chưa có Vùng che nào phủ");
    assert_eq!(review.state().manual_regions().len(), 2);
}

#[test]
fn a_suggested_seal_the_user_deleted_is_not_placed_again() {
    let mut review = opened();
    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0)]))).unwrap();
    let id = review.state().manual_regions()[0].id.clone();
    review.change(|s| Ok(s.remove_manual_region(&id))).unwrap();

    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0), seal_at(100.0)]))).unwrap();

    assert_eq!(seals(&review), [seal_at(100.0)]);
}

#[test]
fn a_small_mention_box_inside_a_seal_does_not_stop_the_seal_being_covered() {
    let mut review = opened();
    // OCR đọc được chữ trong con dấu và chữ đó đã là một Lần nhắc ("Nguyễn Văn An", dòng 1).
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn An", Person))).unwrap();
    let over_line_one = region(0, (40.0, 60.0, 260.0, 120.0));

    review.change(|s| Ok(s.suggest_seals(vec![over_line_one]))).unwrap();

    assert_eq!(seals(&review), [over_line_one]);
}

#[test]
fn a_suggested_seal_moved_elsewhere_is_not_placed_again_where_it_was() {
    let mut review = opened();
    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0)]))).unwrap();
    let moved = ManualRegion { region: seal_at(450.0), ..review.state().manual_regions()[0].clone() };
    review.change(|s| Ok(s.update_manual_region(moved))).unwrap();

    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0)]))).unwrap();

    assert_eq!(seals(&review), [seal_at(450.0)]);
}

fn marking(review: &Review) -> bool {
    case(review).marking_ground_truth()
}

#[test]
fn marking_ground_truth_can_be_switched_on_only_while_the_case_has_no_entities() {
    let mut review = opened();
    draw(&mut review, "a", 50.0);

    review.set_marking_ground_truth(true).expect("Vùng che vẽ tay chưa gắn không tính");
    assert!(marking(&review));
    review.set_marking_ground_truth(false).unwrap();
    review
        .change(|s| {
            add_entity(s.case_mut(), "Nguyễn Văn Hùng", Person);
            Ok(())
        })
        .unwrap();

    assert!(review.set_marking_ground_truth(true).is_err(), "đã có Thực thể");
    assert!(!marking(&review));
}

#[test]
fn switching_marking_ground_truth_is_not_a_step_and_survives_undo_and_redo() {
    let mut review = opened();
    draw(&mut review, "a", 50.0);

    review.set_marking_ground_truth(true).unwrap();
    assert!(!review.can_redo(), "Làm lại vẫn như trước");
    assert!(review.undo().is_some(), "bước Hoàn tác là bước vẽ tay");

    assert!(review.state().manual_regions().is_empty() && marking(&review), "Hoàn tác không tắt chế độ");
    assert!(review.redo().is_some());
    assert!(marking(&review), "Làm lại không tắt chế độ");
    review.set_marking_ground_truth(false).unwrap();
    assert!(review.undo().is_some());
    assert!(!marking(&review), "Hoàn tác không bật lại chế độ");
}

#[test]
fn seals_can_be_suggested_when_ocr_failed() {
    let (mut review, doc) = awaiting_ocr();

    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0)]))).unwrap();

    assert_eq!(seals(&review), [seal_at(300.0)]);
    let plan = review.state().redaction_plan_for(doc).unwrap();
    assert_eq!(plan.regions.len(), 1, "Bản đã che che con dấu dù không có chữ OCR");
    assert!(review.undo().is_some(), "Hoàn tác được");
}

#[test]
fn undoing_back_to_entities_made_before_marking_ground_truth_leaves_the_mode() {
    // Thực thể có từ trước khi bật chế độ (có thể đã Che đồng loạt) không được
    // quay lại dưới chế độ đánh dấu Dữ liệu chuẩn.
    let mut review = opened();
    let hung = review
        .change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn Hùng", Person)))
        .unwrap();
    review.change(|s| Ok(s.case_mut().remove_entity(hung))).unwrap();
    review.set_marking_ground_truth(true).unwrap();

    assert!(review.undo().is_some());

    assert!(!case(&review).entities().is_empty() && !marking(&review), "Thực thể có từ trước: chế độ tắt");
    assert!(review.redo().is_some());
    assert!(marking(&review), "Làm lại về Hồ sơ trống: chế độ vẫn bật");
}

#[test]
fn a_new_entity_is_not_propagated_once_marking_ground_truth_is_switched_on() {
    let mut review = opened();
    review.set_marking_ground_truth(true).unwrap();

    review
        .change(|s| {
            let case = s.case_mut();
            let first = case.search("Hùng", EXACT).into_iter().next().expect("có trong văn bản").mention;
            case.add_mentions(Target::New { entity_type: Person, value: "Hùng".into() }, vec![first])?;
            case.propagate_after_new_entity();
            Ok(())
        })
        .unwrap();

    let hung = case(&review).entities().into_iter().find(|e| e.value == "Hùng").unwrap();
    assert_eq!(hung.mentions.len(), 1, "mọi Lần nhắc do người đánh dấu chọn");
}

#[test]
fn clearing_removes_everything_redacted_in_one_step_that_undo_brings_back() {
    let mut review = opened();
    review.change(|s| common::suggest_in_the_document(s.case_mut(), &[Person])).unwrap();
    let an = id_of(&review, "Nguyễn Văn An");
    review.change(|s| s.case_mut().set_kept(an, true)).unwrap();
    let hoa = id_of(&review, "Lê Thị Hoa");
    review.change(|s| Ok(s.case_mut().remove_entity(hoa))).unwrap();
    draw(&mut review, "a", 50.0);
    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0)]))).unwrap();

    // Hoàn tác trả lại đúng như trước, kể cả các chỗ đã xoá.
    act(&mut review, "Xoá hết chỗ che", |s| Ok(s.clear()));

    assert!(case(&review).entities().is_empty(), "kể cả Thực thể Giữ lại");
    assert_eq!(review.state().manual_regions(), [], "Vùng che vẽ tay và con dấu");
    assert!(review.state().redaction_plan().regions.is_empty(), "Bản đã che không che gì");
    assert!(!review.state().can_clear(), "không còn gì để xoá");
}

#[test]
fn after_clearing_a_deleted_seal_is_suggested_again() {
    let mut review = opened();
    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0)]))).unwrap();
    let id = review.state().manual_regions()[0].id.clone();
    review.change(|s| Ok(s.remove_manual_region(&id))).unwrap();
    assert!(review.state().can_clear(), "còn nhớ chỗ con dấu đã xoá");

    review.change(|s| Ok(s.clear())).unwrap();
    review.change(|s| Ok(s.suggest_seals(vec![seal_at(300.0)]))).unwrap();

    assert_eq!(seals(&review), [seal_at(300.0)]);
}

#[test]
fn clearing_is_possible_while_only_removed_places_are_remembered() {
    let mut review = opened();
    assert!(!review.state().can_clear(), "Hồ sơ vừa mở: không có gì để xoá");
    let hung = review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn Hùng", Person))).unwrap();
    review.change(|s| Ok(s.case_mut().remove_entity(hung))).unwrap();
    assert!(case(&review).entities().is_empty() && review.state().manual_regions().is_empty());

    assert!(review.state().can_clear(), "còn nhớ chỗ đã xoá");
    review.change(|s| Ok(s.clear())).unwrap();
    assert!(!review.state().can_clear());
}

#[test]
fn clearing_before_ocr_finishes_removes_hand_drawn_regions() {
    let (mut review, _) = awaiting_ocr();
    draw(&mut review, "a", 50.0);
    assert!(review.state().can_clear());

    review.change(|s| Ok(s.clear())).unwrap();

    assert_eq!(review.state().manual_regions(), []);
    assert!(review.undo().is_some(), "Hoàn tác được");
    assert_eq!(review.state().manual_regions(), [drawn("a", 50.0)]);
}

#[test]
fn marking_ground_truth_can_be_switched_on_after_clearing() {
    let mut review = opened();
    review.change(|s| Ok(add_entity(s.case_mut(), "Nguyễn Văn Hùng", Person))).unwrap();

    review.change(|s| Ok(s.clear())).unwrap();

    review.set_marking_ground_truth(true).expect("Hồ sơ không còn Thực thể");
    assert!(marking(&review));
}

#[test]
fn removing_a_document_drops_manual_regions_and_seal_suggestions_on_its_pages() {
    let mut case = Case::empty();
    let first = case
        .add_document("cao-trang.pdf", lines_doc(&[&["Bị can Nguyễn Văn An, sinh năm 1985."]]))
        .unwrap();
    case.add_document("ban-an.pdf", lines_doc(&[&["Bị hại là ông Trần Văn Bình."]])).unwrap();
    let mut review = Review::new(case);
    // Vẽ tay trên Tài liệu đầu, Đề xuất con dấu trên Tài liệu sau.
    review.change(|s| {
        s.add_manual_region(drawn("vung-1", 10.0));
        Ok(())
    }).unwrap();
    review.change(|s| {
        s.add_manual_region(ManualRegion {
            id: "vung-2".into(),
            region: region(1, (150.0, 65.0, 40.0, 25.0)),
            seal: false,
        });
        Ok(())
    }).unwrap();
    review.change(|s| {
        s.suggest_seals(vec![region(1, (300.0, 65.0, 40.0, 25.0))]);
        Ok(())
    }).unwrap();
    assert_eq!(review.state().manual_regions().len(), 3);

    review.remove_document(first).unwrap();

    let state = review.state();
    // Chỉ còn Vùng che của Tài liệu sau, đánh số trang lại từ 0.
    assert_eq!(state.manual_regions().len(), 2);
    assert!(state.manual_regions().iter().all(|r| r.region.page == 0));
    // Đề xuất lại không đặt Vùng che con dấu ở chỗ cũ.
    let mut again = state.clone();
    again.suggest_seals(vec![region(0, (150.0, 65.0, 40.0, 25.0))]);
    assert_eq!(again.manual_regions().len(), 2, "chỗ đã Đề xuất con dấu không đặt lại");
    // Gỡ Tài liệu xoá lịch sử Hoàn tác.
    assert!(!review.can_undo(), "Gỡ Tài liệu không Hoàn tác được");
}

#[test]
fn undoing_a_person_redaction_change_reports_its_document() {
    // Hồ sơ chưa có Thực thể: đổi Cách che Người không đổi Vùng che nào, nhưng
    // Tên nhãn tương lai đổi theo nên vẫn tính là đổi Tài liệu đó.
    let mut review = opened();
    let doc = review.state().case().documents()[0].id;
    review
        .change(|s| {
            s.case_mut().set_person_redaction(engine::PersonRedaction::GivenName);
            Ok(())
        })
        .unwrap();
    assert_eq!(review.undo().expect("Hoàn tác được"), [doc]);
}
