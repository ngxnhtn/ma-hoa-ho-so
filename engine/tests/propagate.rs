//! Lan truyền: từ các Thực thể đã biết, tìm mọi Lần nhắc khác trong Tài liệu
//! (văn bản giả lập; tên, địa chỉ đều là giả).

mod common;

use common::{EXACT, lines_doc};
use engine::EntityType::{self, *};
use engine::{Case, EntityId, Target};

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

/// (chữ, Cần duyệt) của các Lần nhắc của Thực thể `id`.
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
fn other_types_spread_by_their_whole_value_numbers_exactly_and_birth_dates_not_at_all() {
    let mut case = case(&[
        "Điện thoại: 0912345678; còn số 0912345679 là của người khác. Sinh năm 1990.",
        "Gọi 0912345678 nhiều lần; trú tại thôn Đông, xã Tân Lập; về thôn Đông, xã Tân Lập; năm 1990 đã",
    ]);
    let phone = add_first(&mut case, "0912345678", Contact);
    let home = add_first(&mut case, "thôn Đông, xã Tân Lập", Address);
    let year = add_first(&mut case, "1990", BirthDate);

    case.propagate();

    assert_eq!(mentions_of(&case, phone), ["0912345678", "0912345678"]);
    assert_eq!(mentions_of(&case, home).len(), 2);
    assert_eq!(mentions_of(&case, year), ["1990"]);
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
fn a_mention_the_user_removed_is_not_spread_to_again() {
    let mut case = case(&["Bị cáo: Lê Văn Bình; Bình thường thì Bình đi làm."]);
    let binh = add_first(&mut case, "Lê Văn Bình", Person);
    case.propagate();
    assert_eq!(mentions_of(&case, binh), ["Lê Văn Bình", "Bình"]);

    case.remove_mention(engine::MentionRef { entity: binh, index: 1 }).unwrap();
    case.propagate();

    assert_eq!(mentions_of(&case, binh), ["Lê Văn Bình"]);
}

#[test]
fn one_word_names_spread_only_as_capitalised_lone_words_with_exact_diacritics() {
    let mut case = case(&["Bị cáo: Hiện; ông Trọng đến. Điện thoại của Hiện ở trong túi, điện thoại của trọng tài."]);
    let hien = add_first(&mut case, "Hiện", Person);
    let trong = add_first(&mut case, "Trọng", Person);

    case.propagate();

    assert_eq!(mentions_of(&case, hien), ["Hiện", "Hiện"]);
    assert_eq!(mentions_of(&case, trong), ["Trọng"]);
}

#[test]
fn short_values_and_matches_with_other_capitalisation_do_not_spread() {
    let mut case = case(&[
        "Quyết định số 15 ngày 15 tháng 3; sinh tại Hà Nội; Công an xã Tân Lập; vì xã hội và xã tân lập;",
        "về Hà Nội ngày 15; Công an xã Tân Lập đến.",
    ]);
    let number = add_first(&mut case, "15", DocumentNumber);
    let city = add_first(&mut case, "Hà Nội", Address);
    let ward = add_first(&mut case, "xã Tân Lập", Jurisdiction);

    case.propagate();

    assert_eq!(mentions_of(&case, number), ["15"]);
    assert_eq!(mentions_of(&case, city), ["Hà Nội"]);
    assert_eq!(mentions_of(&case, ward), ["xã Tân Lập", "xã Tân Lập"]);
}
