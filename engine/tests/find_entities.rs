//! Tìm Thực thể theo chữ gõ trong ô lọc hay chữ vừa bôi đen, khớp gần đúng
//! (gợi ý trong menu "Thêm vào" khi bôi đen chữ). Tên đều là giả.

mod common;

use common::{add_entity, lines_doc};
use engine::Case;
use engine::EntityType::*;
use engine::QueryKind::{Selected, Typed};

/// Người #1 Nguyễn Văn Hùng, Người #2 Trần Mạnh Hưng, Người #3 Lê Thị Hoa,
/// Địa chỉ #1 thôn Phúc Hòa.
fn case() -> Case {
    let mut case = Case::new(lines_doc(&[&[
        "Bị cáo Nguyễn Văn Hùng, bị hại Trần Mạnh Hưng,",
        "người làm chứng Lê Thị Hoa, trú tại thôn Phúc Hòa.",
    ]]));
    add_entity(&mut case, "Nguyễn Văn Hùng", Person);
    add_entity(&mut case, "Trần Mạnh Hưng", Person);
    add_entity(&mut case, "Lê Thị Hoa", Person);
    add_entity(&mut case, "thôn Phúc Hòa", Address);
    case
}

/// Những tên chỉ na ná nhau, và một năm sinh.
fn look_alikes() -> Case {
    let mut case = Case::new(lines_doc(&[&["Võ Văn Anh, Nguyễn Anh Minh, Đỗ Hải, sinh năm 1985."]]));
    for name in ["Võ Văn Anh", "Nguyễn Anh Minh", "Đỗ Hải"] {
        add_entity(&mut case, name, Person);
    }
    add_entity(&mut case, "1985", BirthDate);
    case
}

/// Giá trị gốc của các Thực thể khớp chữ gõ trong ô lọc, giống nhất trước.
fn found(case: &Case, typed: &str) -> Vec<String> {
    values(case, case.find_entities(typed, Typed))
}

/// Như [`found`], với chữ vừa bôi đen trên trang.
fn like(case: &Case, selected: &str) -> Vec<String> {
    values(case, case.find_entities(selected, Selected))
}

fn values(case: &Case, matches: Vec<engine::EntityMatch>) -> Vec<String> {
    let value = |id| case.entities().into_iter().find(|e| e.id == id).unwrap().value;
    matches.into_iter().map(|m| value(m.id)).collect()
}

const NOTHING: [&str; 0] = [];

#[test]
fn typing_without_diacritics_finds_the_entity() {
    let case = case();

    assert_eq!(found(&case, "nguyen van hung"), ["Nguyễn Văn Hùng"]);
    assert_eq!(found(&look_alikes(), "do hai"), ["Đỗ Hải"], "đ gõ thành d");
}

#[test]
fn typing_the_start_of_each_word_finds_the_entity() {
    let case = case();

    assert_eq!(found(&case, "ng v hung"), ["Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "tr m"), ["Trần Mạnh Hưng"]);
}

#[test]
fn typing_initials_finds_the_entity() {
    let case = case();

    assert_eq!(found(&case, "nvh"), ["Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "LTH"), ["Lê Thị Hoa"]);
}

#[test]
fn a_typo_of_one_letter_in_a_longer_word_still_finds_the_entity() {
    let case = case();

    assert_eq!(found(&case, "Nguyen Van Hong"), ["Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "Tran Mamh Hung"), ["Trần Mạnh Hưng"]);
}

#[test]
fn a_given_name_alone_finds_everyone_with_that_name_with_matching_diacritics_first() {
    let case = case();

    assert_eq!(found(&case, "Hưng"), ["Trần Mạnh Hưng", "Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "Hòa"), ["thôn Phúc Hòa", "Lê Thị Hoa"]);
}

#[test]
fn closer_matches_come_first() {
    let mut case = Case::new(lines_doc(&[&["Ông Lê Toan, bà Lê Hoàng Mai, anh Lê Hoàn, chị Lê Hoanh, cô Lê Hoan."]]));
    for name in ["Lê Toan", "Lê Hoàng Mai", "Lê Hoàn", "Lê Hoanh", "Lê Hoan"] {
        add_entity(&mut case, name, Person);
    }

    assert_eq!(
        found(&case, "Hoan"),
        ["Lê Hoan", "Lê Hoàn", "Lê Hoanh", "Lê Hoàng Mai", "Lê Toan"],
        "đúng cả từ, rồi đúng khi bỏ dấu, rồi đầu từ, rồi sai một ký tự"
    );
}

#[test]
fn short_words_and_numbers_must_be_typed_exactly() {
    let case = look_alikes();

    assert_eq!(found(&case, "Hồ Văn An"), NOTHING, "Hồ không phải Võ");
    assert_eq!(found(&case, "1986"), NOTHING);
    assert_eq!(found(&case, "Phạm"), NOTHING);
    assert_eq!(found(&case, " , "), NOTHING);
}

#[test]
fn the_label_can_be_typed_too() {
    let case = case();

    assert_eq!(found(&case, "người 2"), ["Trần Mạnh Hưng"]);
    assert_eq!(found(&case, "địa chỉ"), ["thôn Phúc Hòa"]);
}

#[test]
fn a_selection_finds_the_entity_it_names_even_when_ocr_misread_it() {
    let case = case();

    assert_eq!(like(&case, "Nguyên Vản Hủng"), ["Nguyễn Văn Hùng"], "lệch dấu");
    assert_eq!(like(&case, "Lê Th1 Hoa"), ["Lê Thị Hoa"], "1 đọc nhầm từ i");
    assert_eq!(like(&case, "Nguyễn Vàn Hùmg"), ["Nguyễn Văn Hùng"], "sai một ký tự");
}

#[test]
fn a_selection_with_words_around_the_name_or_only_part_of_it_finds_the_entity() {
    let case = case();

    assert_eq!(like(&case, "bị cáo Nguyễn Văn Hùng"), ["Nguyễn Văn Hùng"]);
    assert_eq!(like(&case, "Hùng"), ["Nguyễn Văn Hùng", "Trần Mạnh Hưng"]);
    assert_eq!(like(&look_alikes(), "sinh năm 1985"), ["1985"]);
}

#[test]
fn a_selection_does_not_bring_up_names_that_merely_look_alike() {
    let case = look_alikes();

    assert_eq!(like(&case, "Hồ Văn An"), NOTHING);
    assert_eq!(like(&case, "Nam"), NOTHING, "không khớp chữ cái đầu");
    assert_eq!(like(&case, "Hà"), NOTHING, "không khớp đầu từ");
    assert_eq!(like(&case, "1986"), NOTHING);
    assert_eq!(like(&case, "Người #1"), NOTHING, "Nhãn không có trên trang");
}
