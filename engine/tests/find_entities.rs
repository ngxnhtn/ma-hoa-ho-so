//! Tìm Thực thể theo chữ gõ hay chữ bôi đen, khớp gần đúng (gợi ý trong menu
//! "Thêm vào" khi bôi đen chữ). Tên đều là giả.

mod common;

use common::{add_entity, lines_doc};
use engine::Case;
use engine::EntityType::*;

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

/// Giá trị gốc của các Thực thể khớp, giống nhất trước.
fn found(case: &Case, query: &str) -> Vec<String> {
    let value = |id| case.entities().into_iter().find(|e| e.id == id).unwrap().value;
    case.find_entities(query).into_iter().map(|m| value(m.id)).collect()
}

#[test]
fn text_without_diacritics_or_with_misread_diacritics_finds_the_entity() {
    let case = case();

    assert_eq!(found(&case, "nguyen van hung"), ["Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "Nguyên Vản Hủng"), ["Nguyễn Văn Hùng"], "chữ bôi đen OCR đọc lệch dấu");
}

#[test]
fn the_start_of_each_word_finds_the_entity() {
    let case = case();

    assert_eq!(found(&case, "ng v hung"), ["Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "tr m"), ["Trần Mạnh Hưng"]);
}

#[test]
fn initials_find_the_entity() {
    let case = case();

    assert_eq!(found(&case, "nvh"), ["Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "LTH"), ["Lê Thị Hoa"]);
}

#[test]
fn a_typo_or_ocr_misreading_in_each_word_still_finds_the_entity() {
    let case = case();

    assert_eq!(found(&case, "Nguyen Van Hong"), ["Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "Lê Thj Hoa"), ["Lê Thị Hoa"]);
}

#[test]
fn a_given_name_alone_finds_everyone_with_that_name_with_matching_diacritics_first() {
    let case = case();

    assert_eq!(found(&case, "Hưng"), ["Trần Mạnh Hưng", "Nguyễn Văn Hùng"]);
    assert_eq!(found(&case, "Hòa"), ["thôn Phúc Hòa", "Lê Thị Hoa"]);
}

#[test]
fn closer_matches_come_first() {
    let mut case = Case::new(lines_doc(&[&["Ông Lê Hà, bà Lê Hoàng Mai, anh Lê Hòa, chị Lê Hoan, cô Lê Hoa."]]));
    for name in ["Lê Hà", "Lê Hoàng Mai", "Lê Hòa", "Lê Hoan", "Lê Hoa"] {
        add_entity(&mut case, name, Person);
    }

    assert_eq!(
        found(&case, "Hoa"),
        ["Lê Hoa", "Lê Hòa", "Lê Hoan", "Lê Hoàng Mai", "Lê Hà"],
        "đúng cả từ, rồi đúng khi bỏ dấu, rồi đầu từ, rồi sai một ký tự"
    );
}

#[test]
fn unrelated_text_matches_nothing() {
    let case = case();

    assert_eq!(found(&case, "Bình"), Vec::<String>::new());
    assert_eq!(found(&case, " , "), Vec::<String>::new());
}

#[test]
fn the_label_can_be_typed_too() {
    let case = case();

    assert_eq!(found(&case, "người 2"), ["Trần Mạnh Hưng"]);
    assert_eq!(found(&case, "địa chỉ"), ["thôn Phúc Hòa"]);
}
