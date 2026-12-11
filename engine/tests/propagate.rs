//! Che đồng loạt: từ các Thực thể đã biết, tìm mọi Lần nhắc khác trong Tài liệu
//! (văn bản giả lập; tên, địa chỉ đều là giả).

mod common;

use common::{EXACT, lines_doc};
use engine::EntityType::{self, *};
use engine::{Case, EntityId, GroundTruth, Target};

/// Hồ sơ một trang, mỗi phần tử là một dòng.
fn case(lines: &[&str]) -> Case {
    Case::new(lines_doc(&[lines]))
}

/// Gắn chỗ đầu tiên khớp đúng `query` vào một Thực thể mới.
fn add_first(case: &mut Case, query: &str, entity_type: EntityType) -> EntityId {
    let first = case.search(query, EXACT).into_iter().next().expect("có trong văn bản").mention;
    case.add_mentions(Target::New { entity_type, value: query.into() }, vec![first]).unwrap()
}

/// Chữ các Lần nhắc của Thực thể `id`, theo thứ tự đọc.
fn mentions_of(case: &Case, id: EntityId) -> Vec<String> {
    let e = case.entities().into_iter().find(|e| e.id == id).expect("Thực thể còn đó");
    e.mentions.into_iter().map(|m| m.text).collect()
}

#[test]
fn a_full_name_is_found_again_even_with_wrong_diacritics_from_ocr() {
    let mut case = case(&[
        "Bị cáo: Khuất Văn Thanh, sinh năm 1986;",
        "Khuất Văn Thanh khai nhận; Khuât Vàn Thành đã nộp tiền.",
    ]);
    let thanh = add_first(&mut case, "Khuất Văn Thanh", Person);

    case.propagate();

    assert_eq!(mentions_of(&case, thanh), ["Khuất Văn Thanh", "Khuất Văn Thanh", "Khuât Vàn Thành"]);
}

#[test]
fn a_given_name_borne_by_one_person_is_that_person() {
    let mut case = case(&[
        "Bị cáo: Khuất Văn Thanh, sinh năm 1986; Bị hại: Lê Thị Hoa.",
        "Ngày 5/1, bị cáo Thanh gặp chị Hoa. Thanh, Hoa cùng đi.",
    ]);
    let thanh = add_first(&mut case, "Khuất Văn Thanh", Person);
    let hoa = add_first(&mut case, "Lê Thị Hoa", Person);

    case.propagate();

    assert_eq!(mentions_of(&case, thanh), ["Khuất Văn Thanh", "Thanh", "Thanh"]);
    assert_eq!(mentions_of(&case, hoa), ["Lê Thị Hoa", "Hoa", "Hoa"]);
}

/// (chữ, Chưa chắc) của các Lần nhắc của Thực thể `id`.
fn flagged(case: &Case, id: EntityId) -> Vec<(String, bool)> {
    let e = case.entities().into_iter().find(|e| e.id == id).expect("Thực thể còn đó");
    e.mentions.into_iter().map(|m| m.text).zip(e.needs_review).collect()
}

#[test]
fn a_given_name_shared_by_two_people_goes_to_the_nearest_one_before_it_and_needs_review() {
    let mut case = case(&[
        "Bị cáo Nguyễn Văn Hùng gặp bị hại Trần Mạnh Hùng.",
        "Hùng bỏ chạy. Ngày 3/2, Nguyễn Văn Hùng về nhà, Hùng ngủ.",
    ]);
    let nguyen = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let tran = add_first(&mut case, "Trần Mạnh Hùng", Person);

    case.propagate();

    let (yes, no) = (true, false);
    assert_eq!(
        flagged(&case, nguyen),
        [("Nguyễn Văn Hùng".into(), no), ("Nguyễn Văn Hùng".into(), no), ("Hùng".into(), yes)]
    );
    assert_eq!(flagged(&case, tran), [("Trần Mạnh Hùng".into(), no), ("Hùng".into(), yes)]);
}

#[test]
fn parents_sharing_the_surname_stay_separate_people() {
    let mut case = case(&[
        "Bị cáo: Khuất Văn Nam; Bố đẻ: Khuất Văn Thành; Mẹ đẻ: Khuất Thị Bình.",
        "Khuất Văn Nam là con của Khuất Văn Thành. Bố Thành và mẹ Bình đến dự.",
    ]);
    let nam = add_first(&mut case, "Khuất Văn Nam", Person);
    let thanh = add_first(&mut case, "Khuất Văn Thành", Person);
    let binh = add_first(&mut case, "Khuất Thị Bình", Person);

    case.propagate();

    assert_eq!(mentions_of(&case, nam), ["Khuất Văn Nam", "Khuất Văn Nam"]);
    assert_eq!(mentions_of(&case, thanh), ["Khuất Văn Thành", "Khuất Văn Thành", "Thành"]);
    assert_eq!(mentions_of(&case, binh), ["Khuất Thị Bình", "Bình"]);
}

#[test]
fn given_names_inside_place_names_field_values_and_common_words_are_not_people() {
    let mut case = case(&[
        "Bị cáo: Lê Văn Nam; Bị hại: Phạm Văn Thành; Người làm chứng: Đỗ Văn An.",
        "Giới tính: Nam; Quốc tịch: Việt Nam. Thành phố Hà Nội. An ninh trật tự; An khai.",
    ]);
    let nam = add_first(&mut case, "Lê Văn Nam", Person);
    let thanh = add_first(&mut case, "Phạm Văn Thành", Person);
    let an = add_first(&mut case, "Đỗ Văn An", Person);

    case.propagate();

    assert_eq!(mentions_of(&case, nam), ["Lê Văn Nam"]);
    assert_eq!(mentions_of(&case, thanh), ["Phạm Văn Thành"]);
    assert_eq!(mentions_of(&case, an), ["Đỗ Văn An", "An"]);
}

#[test]
fn a_misread_full_name_matching_two_people_needs_review_but_exact_spellings_stay_with_their_owner() {
    let mut case = case(&[
        "Bị cáo Nguyễn Văn Hùng và bị cáo Nguyễn Văn Hưng.",
        "Nguyễn Văn Hưng khai; Nguyễn Văn Hung im lặng.",
    ]);
    let hung = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let hưng = add_first(&mut case, "Nguyễn Văn Hưng", Person);

    case.propagate();

    let (yes, no) = (true, false);
    assert_eq!(flagged(&case, hung), [("Nguyễn Văn Hùng".into(), no)]);
    assert_eq!(
        flagged(&case, hưng),
        [("Nguyễn Văn Hưng".into(), no), ("Nguyễn Văn Hưng".into(), no), ("Nguyễn Văn Hung".into(), yes)]
    );
}

#[test]
fn other_types_propagate_by_their_whole_value_numbers_exactly_even_a_birth_year_marked_by_hand() {
    // Năm sinh không có Nhãn che riêng: che tay vào Khác thì Che đồng loạt như mọi
    // giá trị khác (che thừa "năm 1990 đã…" an toàn hơn để lọt).
    let mut case = case(&[
        "Điện thoại: 0912345678; còn số 0912345679 là của người khác. Sinh năm 1990.",
        "Gọi 0912345678 nhiều lần; trú tại thôn Đông, xã Tân Lập; về thôn Đông, xã Tân Lập; năm 1990 đã",
    ]);
    let phone = add_first(&mut case, "0912345678", IdNumber);
    let home = add_first(&mut case, "thôn Đông, xã Tân Lập", Address);
    let year = add_first(&mut case, "1990", Other);
    case.set_category(year, "Ngày sinh").unwrap();

    case.propagate();

    assert_eq!(mentions_of(&case, phone), ["0912345678", "0912345678"]);
    assert_eq!(mentions_of(&case, home).len(), 2);
    assert_eq!(mentions_of(&case, year), ["1990", "1990"]);
}

#[test]
fn a_suggested_lone_given_name_joins_the_one_person_with_that_full_name() {
    let mut case = case(&["Bị cáo: Nguyễn Văn Hùng, sinh năm 1990;", "sau đó anh Hùng về nhà."]);
    let s = engine::suggest(case.text());
    case.apply_suggestions(s);

    case.propagate();

    let people: Vec<_> = case.entities().into_iter().filter(|e| e.entity_type == Person).collect();
    assert_eq!(people.len(), 1, "{people:?}");
    let texts: Vec<_> = people[0].mentions.iter().map(|m| m.text.as_str()).collect();
    assert_eq!(texts, ["Nguyễn Văn Hùng", "Hùng"]);
}

#[test]
fn a_mention_the_user_removed_is_not_propagated_to_again() {
    let mut case = case(&["Bị cáo: Lê Văn Bình; Bình thường thì Bình đi làm."]);
    let binh = add_first(&mut case, "Lê Văn Bình", Person);
    case.propagate();
    assert_eq!(mentions_of(&case, binh), ["Lê Văn Bình", "Bình"]);

    case.remove_mention(engine::MentionRef { entity: binh, index: 1 }).unwrap();
    case.propagate();

    assert_eq!(mentions_of(&case, binh), ["Lê Văn Bình"]);
}

#[test]
fn one_word_names_propagate_only_as_capitalised_lone_words_with_exact_diacritics() {
    let mut case = case(&["Bị cáo: Hiện; ông Trọng đến. Điện thoại của Hiện ở trong túi, điện thoại của trọng tài."]);
    let hien = add_first(&mut case, "Hiện", Person);
    let trong = add_first(&mut case, "Trọng", Person);

    case.propagate();

    assert_eq!(mentions_of(&case, hien), ["Hiện", "Hiện"]);
    assert_eq!(mentions_of(&case, trong), ["Trọng"]);
}

#[test]
fn short_values_and_matches_with_other_capitalisation_do_not_propagate() {
    let mut case = case(&[
        "Quyết định số 15 ngày 15 tháng 3; sinh tại Hà Nội; Công an xã Tân Lập; vì xã hội và xã tân lập;",
        "về Hà Nội ngày 15; Công an xã Tân Lập đến.",
    ]);
    let number = add_first(&mut case, "15", DocumentNumber);
    let city = add_first(&mut case, "Hà Nội", Address);
    let ward = add_first(&mut case, "xã Tân Lập", Address);

    case.propagate();

    assert_eq!(mentions_of(&case, number), ["15"]);
    assert_eq!(mentions_of(&case, city), ["Hà Nội"]);
    assert_eq!(mentions_of(&case, ward), ["xã Tân Lập", "xã Tân Lập"]);
}

#[test]
fn a_given_name_after_a_capitalised_sentence_opener_is_found() {
    let mut case = case(&[
        "Bị cáo: Lê Văn Hùng; khi đến nơi thì bị bắt. Khi Hùng đến nơi, sau đó thấy công an.",
        "Sau Hùng khai nhận. Nguyễn Hùng là người làm chứng.",
    ]);
    let hung = add_first(&mut case, "Lê Văn Hùng", Person);

    case.propagate();

    // "Khi", "Sau" viết thường ở chỗ khác: chữ đầu câu, không phải họ. "Nguyễn" thì là họ
    // của một người khác.
    assert_eq!(mentions_of(&case, hung), ["Lê Văn Hùng", "Hùng", "Hùng"]);
}

#[test]
fn a_given_name_after_a_surname_or_place_word_opening_a_sentence_is_not_found() {
    let mut case = case(&[
        "Bị cáo: Lê Văn Hùng; hồ sơ vụ án; về phố cổ. Hồ Hùng là người làm chứng.",
        "Bị hại: Nguyễn Thị Huế. Phố Huế đông người.",
    ]);
    let hung = add_first(&mut case, "Lê Văn Hùng", Person);
    let hue = add_first(&mut case, "Nguyễn Thị Huế", Person);

    case.propagate();

    // "hồ", "phố" có viết thường trong Tài liệu, nhưng "Hồ" là họ, "Phố" là địa danh.
    assert_eq!(mentions_of(&case, hung), ["Lê Văn Hùng"]);
    assert_eq!(mentions_of(&case, hue), ["Nguyễn Thị Huế"]);
}

#[test]
fn a_jurisdiction_is_not_propagated_to_its_place_named_elsewhere() {
    let mut case = case(&["Tòa án nhân dân huyện Gia Lâm xét xử; bị cáo về huyện Gia Lâm sinh sống."]);
    let jurisdiction = add_first(&mut case, "huyện Gia Lâm", Jurisdiction);

    case.propagate();

    // Chỉ địa danh trong tên Tòa án, Viện kiểm sát, Thi hành án là Khu vực.
    assert_eq!(mentions_of(&case, jurisdiction), ["huyện Gia Lâm"]);
}

#[test]
fn a_second_person_with_the_same_given_name_flags_given_names_already_assigned() {
    let mut case = case(&["Bị cáo Nguyễn Văn Hùng; Hùng khai.", "Bị hại Trần Mạnh Hùng; Hùng đến."]);
    let nguyen = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    case.propagate();
    assert_eq!(flagged(&case, nguyen), [("Nguyễn Văn Hùng".into(), false), ("Hùng".into(), false), ("Hùng".into(), false)]);

    add_first(&mut case, "Trần Mạnh Hùng", Person);
    case.propagate();

    assert!(flagged(&case, nguyen).iter().filter(|(t, _)| t == "Hùng").all(|(_, review)| *review), "{:?}", flagged(&case, nguyen));
}

#[test]
fn a_confirmed_given_name_stays_confirmed_when_propagating_again() {
    let mut case = case(&["Bị cáo Nguyễn Văn Hùng gặp Trần Mạnh Hùng.", "Hùng bỏ chạy."]);
    add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let tran = add_first(&mut case, "Trần Mạnh Hùng", Person);
    case.propagate();
    case.mark_reviewed(engine::MentionRef { entity: tran, index: 1 }).unwrap();

    case.propagate();

    assert_eq!(flagged(&case, tran), [("Trần Mạnh Hùng".into(), false), ("Hùng".into(), false)]);
}

#[test]
fn search_results_the_user_declined_are_not_propagated_to() {
    let mut case = case(&["Nguyễn Văn Hùng và Nguyễn Văn Hưng."]);
    let opts = engine::SearchOptions { ignore_diacritics: true, ocr_tolerant: false };
    let mut hits = case.search("Nguyễn Văn Hùng", opts).into_iter().map(|r| r.mention);
    let (first, second) = (hits.next().unwrap(), hits.next().unwrap());
    case.decline(vec![second]);
    let hung = case.add_mentions(Target::New { entity_type: Person, value: first.text.clone() }, vec![first]).unwrap();

    case.propagate();

    assert_eq!(mentions_of(&case, hung), ["Nguyễn Văn Hùng"]);
}

#[test]
fn a_kept_or_relabelled_lone_given_name_is_not_absorbed() {
    let mut case = case(&["Bị cáo: Nguyễn Văn Hùng;", "anh Hùng về; ông Tuấn và Nguyễn Anh Tuấn."]);
    let s = engine::suggest(case.text());
    case.apply_suggestions(s);
    let id = |case: &Case, v: &str| case.entities().into_iter().find(|e| e.value == v).unwrap().id;
    case.set_kept(id(&case, "Hùng"), true).unwrap();
    case.set_custom_label(id(&case, "Tuấn"), Some("Anh T")).unwrap();
    add_first(&mut case, "Nguyễn Anh Tuấn", Person);

    case.propagate();

    let values: Vec<_> = case.entities().into_iter().map(|e| e.value).collect();
    assert!(values.contains(&"Hùng".to_string()) && values.contains(&"Tuấn".to_string()), "{values:?}");
}

#[test]
fn a_compass_direction_is_not_a_given_name() {
    let mut case = case(&["Bị cáo: Lê Văn Nam; về miền Nam rồi đi phía Nam; Nam khai."]);
    let nam = add_first(&mut case, "Lê Văn Nam", Person);

    case.propagate();

    assert_eq!(mentions_of(&case, nam), ["Lê Văn Nam", "Nam"]);
}

#[test]
fn a_new_entity_marked_by_hand_is_propagated_without_any_suggestion() {
    let mut case = case(&["Ngày đó Nguyễn Văn Hùng đi chợ.", "Hùng bỏ chạy."]);
    let hung = add_first(&mut case, "Nguyễn Văn Hùng", Person);

    case.propagate_after_new_entity();

    assert_eq!(mentions_of(&case, hung), ["Nguyễn Văn Hùng", "Hùng"]);
}

#[test]
fn a_ground_truth_opened_to_edit_is_marked_by_hand_and_does_not_propagate() {
    let text = lines_doc(&[&["Ngày đó Nguyễn Văn Hùng đi chợ.", "Hùng bỏ chạy."]]);
    let mut case = Case::from_ground_truth(text, &GroundTruth { document: "x.pdf".into(), entities: vec![] });
    assert!(case.marking_ground_truth());
    let hung = add_first(&mut case, "Nguyễn Văn Hùng", Person);

    case.propagate_after_new_entity();

    assert_eq!(mentions_of(&case, hung), ["Nguyễn Văn Hùng"], "mọi Lần nhắc do người đánh dấu chọn");
}

#[test]
fn a_case_marking_ground_truth_takes_no_suggestions() {
    let text = lines_doc(&[&["Bị cáo: Nguyễn Văn Hùng, sinh năm 1990;"]]);
    let mut case = Case::from_ground_truth(text, &GroundTruth { document: "x.pdf".into(), entities: vec![] });

    assert!(common::suggest_in_the_document(&mut case, &EntityType::ALL).is_err());

    assert!(case.entities().is_empty());
}

#[test]
fn a_person_the_user_knows_only_by_a_given_name_still_shares_it() {
    let mut case = case(&["Bị cáo Nguyễn Văn Hùng khai.", "Hùng đến nhà.", "Người tên Hùng khác."]);
    let nguyen = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let last = case.search("Hùng", EXACT).into_iter().last().unwrap().mention;
    case.add_mentions(Target::New { entity_type: Person, value: "Hùng".into() }, vec![last]).unwrap();

    case.propagate();

    assert_eq!(flagged(&case, nguyen), [("Nguyễn Văn Hùng".into(), false), ("Hùng".into(), true)]);
}
