//! Hồ sơ: gắn kết quả tìm vào Thực thể và đánh Nhãn.

mod common;

use common::{EXACT, add_entity as new_entity, lines_doc};
use engine::{Case, DocumentText, EntityType, Target};

/// Tài liệu một trang.
fn doc(lines: &[&str]) -> DocumentText {
    lines_doc(&[lines])
}

fn labels(case: &Case) -> Vec<(String, String, usize)> {
    case.entities().into_iter().map(|e| (e.label.unwrap_or_default(), e.value, e.mentions.len())).collect()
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
fn entities_know_their_order_of_first_appearance_across_entity_types() {
    let mut case = Case::new(doc(&[
        "Bị cáo Trương Minh Vương trú tại Xóm Minh Tiến",
        "Bị cáo Khuất Văn Thanh trú tại Thôn Phúc Hòa",
    ]));
    new_entity(&mut case, "Thôn Phúc Hòa", EntityType::Address);
    new_entity(&mut case, "Khuất Văn Thanh", EntityType::Person);
    new_entity(&mut case, "Trương Minh Vương", EntityType::Person);
    new_entity(&mut case, "Xóm Minh Tiến", EntityType::Address);

    let order: Vec<(String, usize)> = case.entities().into_iter().map(|e| (e.value, e.appearance)).collect();

    assert_eq!(
        order,
        [
            ("Trương Minh Vương".into(), 0),
            ("Khuất Văn Thanh".into(), 2),
            ("Xóm Minh Tiến".into(), 1),
            ("Thôn Phúc Hòa".into(), 3),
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
    let result = case.add_mentions(Target::Existing(id), again);

    assert!(matches!(result, Err(engine::Error::NothingToAdd)), "báo rõ là không có gì mới");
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
fn entities_are_listed_in_nhan_che_order() {
    let mut case = Case::new(doc(&[
        "Công ty TNHH Hoàng Long, Tòa án nhân dân huyện Gia Lâm, Trường Hoa Sen",
        "điện thoại 0912345678, biển số 29A12345, CCCD 001090012345",
        "Bản án số 12/2025/HS-ST, trú tại Xóm Minh Tiến, bị cáo Trương Minh Vương",
    ]));

    // Thêm theo thứ tự ngược với thứ tự Nhãn che.
    let school = new_entity(&mut case, "Trường Hoa Sen", EntityType::Other);
    case.set_category(school, "Trường học").unwrap();
    new_entity(&mut case, "Hoàng Long", EntityType::Organization);
    new_entity(&mut case, "huyện Gia Lâm", EntityType::Jurisdiction);
    new_entity(&mut case, "001090012345", EntityType::IdNumber);
    new_entity(&mut case, "29A12345", EntityType::IdNumber);
    new_entity(&mut case, "0912345678", EntityType::IdNumber);
    new_entity(&mut case, "12/2025/HS-ST", EntityType::DocumentNumber);
    new_entity(&mut case, "Xóm Minh Tiến", EntityType::Address);
    new_entity(&mut case, "Trương Minh Vương", EntityType::Person);

    let got: Vec<_> = labels(&case).into_iter().map(|(label, value, _)| (label, value)).collect();
    let expected = [
        ("Người #1", "Trương Minh Vương"),
        ("Địa chỉ #1", "Xóm Minh Tiến"),
        ("Số văn bản #1", "12/2025/HS-ST"),
        ("Giấy tờ #1", "0912345678"),
        ("Giấy tờ #2", "29A12345"),
        ("Giấy tờ #3", "001090012345"),
        ("huyện A", "huyện Gia Lâm"),
        ("Tổ chức #1", "Hoàng Long"),
        ("Trường học #1", "Trường Hoa Sen"),
    ];
    assert_eq!(got, expected.map(|(l, v)| (l.to_string(), v.to_string())));
}

#[test]
fn nhan_che_of_entities_are_named_as_in_the_glossary_in_order() {
    // Con dấu, chữ ký là Nhãn che của Vùng che vẽ tay, không phải của Thực thể.
    let names: Vec<_> = EntityType::ALL.iter().map(|t| t.name()).collect();
    assert_eq!(names, ["Tên người", "Địa chỉ", "Số văn bản", "Giấy tờ", "Khu vực", "Tổ chức", "Khác"]);
}

#[test]
fn text_layer_keeps_nothing_of_a_word_that_is_partly_a_mention() {
    // OCR hay dính liền: cả từ bị che trên ảnh nên lớp chữ cũng không được giữ phần còn lại.
    let mut case = Case::new(doc(&["sinh ngày 12/03/1990, Lê-Thành khai"]));
    let year = new_entity(&mut case, "1990", EntityType::Other);
    case.set_category(year, "Ngày sinh").unwrap();
    new_entity(&mut case, "Thành", EntityType::Person);

    let text = case.redaction_plan(&[]).text.unwrap();

    let words: Vec<_> = text.pages[0].words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(words, ["sinh", "ngày", "Ngày sinh #1", "Người #1", "khai"]);
}

#[test]
fn ocr_text_in_decomposed_unicode_is_normalized_before_search_and_redaction() {
    let nfd = "Tha\u{300}nh"; // "Thành" dạng NFD
    let mut case = Case::new(doc(&[&format!("bị cáo {nfd} khai")]));
    new_entity(&mut case, "Thành", EntityType::Person);

    let text = case.redaction_plan(&[]).text.unwrap();

    let words: Vec<_> = text.pages[0].words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(words, ["bị", "cáo", "Người #1", "khai"]);
}

#[test]
fn mention_regions_are_recomputed_from_the_ocr_words_not_trusted_from_the_caller() {
    let mut case = Case::new(doc(&["bị cáo Thành khai"]));
    let mut hit = case.search("Thành", EXACT).remove(0).mention;
    let expected = hit.regions.clone();
    hit.regions[0].rect.x = 500.0; // toạ độ bị sửa ở phía giao diện

    case.add_mentions(Target::New { entity_type: EntityType::Person, value: "Thành".into() }, vec![hit]).unwrap();

    assert_eq!(case.entities()[0].mentions[0].regions, expected);
}

#[test]
fn a_selection_spanning_two_lines_becomes_one_mention_covering_whole_words() {
    // Bôi đen từ giữa "đẻ:Khuất" (dòng 1) tới giữa "Bình," (dòng 2), như khi kéo chuột trên trang.
    let mut case = Case::new(doc(&["Mẹ đẻ:Khuất Thị", "Bình, sinh năm 1963"]));
    let selection = engine::Mention {
        text: String::new(),
        spans: vec![
            engine::WordSpan { page: 0, word: 1, chars: 3..8 },
            engine::WordSpan { page: 0, word: 2, chars: 0..3 },
            engine::WordSpan { page: 0, word: 3, chars: 0..4 },
        ],
        regions: vec![],
    };

    case.add_mentions(Target::New { entity_type: EntityType::Person, value: "Khuất Thị Bình".into() }, vec![selection])
        .unwrap();

    let m = &case.entities()[0].mentions[0];
    assert_eq!(m.text, "Khuất Thị Bình");
    assert_eq!(m.regions.len(), 2, "mỗi dòng một Vùng che, phủ trọn từ OCR");
}

/// Bản án có Người để Đề xuất che tìm; hai người cùng Tên gọi "Hùng".
const COURT: &[&str] = &[
    "Thẩm phán: Ông Nguyễn Văn An; Thư ký: Bà Lê Thị Hoa;",
    "Bị cáo Nguyễn Văn Hùng gặp bị hại Trần Mạnh Hùng.",
    "Hùng bỏ chạy, Hùng ngã.",
];

/// Một Thực thể như người dùng thấy: Tên nhãn, Giá trị gốc, Giữ lại, Lần nhắc, Chưa chắc.
type Shown = (Option<String>, String, bool, Vec<engine::Mention>, Vec<bool>);

/// Các Thực thể như người dùng thấy, không kể mã Thực thể.
fn shown(case: &Case) -> Vec<Shown> {
    case.entities().into_iter().map(|e| (e.label, e.value, e.kept, e.mentions, e.needs_review)).collect()
}

#[test]
fn after_clearing_suggesting_again_redacts_everything_a_new_case_would() {
    let suggested = || {
        let mut case = Case::new(doc(COURT));
        case.set_person_redaction(engine::PersonRedaction::GivenName);
        common::suggest_in_the_document(&mut case, &[EntityType::Person]).unwrap();
        case
    };
    let fresh = suggested();
    assert!(fresh.entities().len() >= 3, "{:?}", shown(&fresh));
    assert!(fresh.entities().iter().any(|e| e.needs_review.contains(&true)), "có Lần nhắc Chưa chắc");

    // Người dùng đã Duyệt: Giữ lại, đặt Tên nhãn tuỳ chỉnh, xoá Thực thể, bỏ chọn kết quả tìm.
    let mut case = suggested();
    let ids: Vec<_> = case.entities().iter().map(|e| e.id).collect();
    case.set_kept(ids[0], true).unwrap();
    case.set_custom_label(ids[1], Some("Bị cáo A")).unwrap();
    case.remove_entity(ids[2]);
    let lone = case.search("Hùng", EXACT).into_iter().filter(|r| r.taken_by.is_none()).map(|r| r.mention).collect();
    case.decline(lone);

    case.clear();

    assert!(case.entities().is_empty(), "kể cả Thực thể Giữ lại, có Tên nhãn tuỳ chỉnh");
    assert_eq!(case.person_redaction(), engine::PersonRedaction::GivenName, "Cách che Người giữ nguyên");
    common::suggest_in_the_document(&mut case, &[EntityType::Person]).unwrap();
    assert_eq!(shown(&case), shown(&fresh), "che lại cả chỗ đã xoá, Chưa chắc như mới, Tên nhãn đánh lại từ đầu");
}

#[test]
fn clearing_keeps_marking_ground_truth() {
    let truth = engine::GroundTruth { document: "x".into(), entities: vec![] };
    let mut case = Case::from_ground_truth(doc(COURT), &truth);
    new_entity(&mut case, "Nguyễn Văn Hùng", EntityType::Person);

    case.clear();

    assert!(case.entities().is_empty());
    assert!(case.marking_ground_truth(), "vẫn đánh dấu Dữ liệu chuẩn");
}

/// Người dùng tạo tay hai người cùng Tên gọi "Hùng", mỗi lần Che đồng loạt.
fn two_hungs(case: &mut Case) {
    for name in ["Nguyễn Văn Hùng", "Trần Mạnh Hùng"] {
        new_entity(case, name, EntityType::Person);
        case.propagate_after_new_entity();
    }
}

#[test]
fn after_clearing_mentions_the_user_had_confirmed_need_review_again() {
    let mut fresh = Case::new(doc(COURT));
    two_hungs(&mut fresh);
    let flagged = |case: &Case| {
        case.entities()
            .into_iter()
            .find_map(|e| Some(engine::MentionRef { entity: e.id, index: e.needs_review.iter().position(|&f| f)? }))
    };
    assert!(flagged(&fresh).is_some(), "chữ Hùng đứng riêng Chưa chắc: {:?}", shown(&fresh));

    let mut case = Case::new(doc(COURT));
    two_hungs(&mut case);
    case.mark_reviewed(flagged(&case).unwrap()).unwrap();
    case.clear();
    two_hungs(&mut case);

    assert_eq!(shown(&case), shown(&fresh));
}
