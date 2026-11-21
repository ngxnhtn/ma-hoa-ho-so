//! Nhận diện tự động bằng luật trên phần lý lịch (văn bản giả lập theo mẫu bản
//! án, cáo trạng; tên, địa chỉ đều là giả).

mod common;

use common::lines_doc;
use engine::EntityType::{self, *};
use engine::suggest;

/// Đề xuất dạng (Loại, chữ), chữ chỉ giữ các token chữ/số cách nhau một dấu cách.
fn found(lines: &[&str]) -> Vec<(EntityType, String)> {
    suggest(&lines_doc(&[lines]).normalized())
        .into_iter()
        .map(|s| (s.entity_type, simplify(&s.mention.text)))
        .collect()
}

fn simplify(s: &str) -> String {
    s.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ")
}

fn has(found: &[(EntityType, String)], t: EntityType, text: &str) -> bool {
    found.iter().any(|(ft, s)| *ft == t && s == text)
}

fn assert_has(found: &[(EntityType, String)], expected: &[(EntityType, &str)]) {
    for (t, text) in expected {
        assert!(has(found, *t, text), "thiếu {t:?} {text:?} trong {found:?}");
    }
}

#[test]
fn defendant_profile_yields_name_birth_year_address_parents_and_detention_number() {
    let f = found(&[
        "1/ Khuất Văn Thanh, sinh năm 1986; Giới tính: Nam; Tên gọi khác:",
        "Không; Nơi sinh và cư trú: Thôn 1, xã Phúc Hòa, huyện Phúc Thọ(Nay thuộc xã",
        "Phúc Thọ), thành phố Hà Nội; Quốc tịch: Việt Nam; Dân tộc: Kinh; Tôn giáo:",
        "Không; Nghề nghiệp: Lao động tự do; Trình độ văn hoá: 9/12; Bố đẻ: Không có",
        "và Mẹ đẻ: Khuất Thị Bình, sinh năm 1963; Vợ, con: chưa có; Tiền án, tiền sự:",
        "Không; Bị cáo bị bắt tạm giữ, tạm giam từ ngày 11/01/2025 và hiện đang tạm",
        "giam tại Trại tạm giam số 01- Công an thành phố Hà Nội(Số giam: 956G2/29B).",
    ]);

    assert_has(
        &f,
        &[
            (Person, "Khuất Văn Thanh"),
            (BirthDate, "1986"),
            (Address, "Thôn 1 xã Phúc Hòa huyện Phúc Thọ Nay thuộc xã Phúc Thọ thành phố Hà Nội"),
            (Person, "Khuất Thị Bình"),
            (BirthDate, "1963"),
            (IdNumber, "956G2 29B"),
        ],
    );
    assert_eq!(f.len(), 6, "không đề xuất gì khác: {f:?}");
}

#[test]
fn court_members_are_found_after_ong_and_ba() {
    let f = found(&[
        "Thẩm phán - Chủ tọa phiên tòa: Ông Khuất Đăng Cường.",
        "Các Hội thẩm nhân dân:",
        "+ Ông Nguyễn Văn Miến.",
        "- Thư ký phiên tòa: Ông Tạ Ngọc Anh- Thư ký Tòa án nhân dân khu vực 10- Hà Nội.",
        "tòa: Bà Lê Thị Hoa- Kiểm sát viên.",
    ]);

    assert_eq!(
        f,
        [
            (Person, "Khuất Đăng Cường".into()),
            (Person, "Nguyễn Văn Miến".into()),
            (Person, "Tạ Ngọc Anh".into()),
            (Person, "Lê Thị Hoa".into()),
        ]
    );
}

#[test]
fn labels_misread_by_ocr_still_trigger_and_tell_nothing_else() {
    let f = found(&[
        "lên gọi khác: Không; Trình dộ văn hoá: 9/12; lồ đề: Không có và Mẹ dẻ: Trần Thị Mai, sinh năm 1960;",
    ]);

    assert_eq!(f, [(Person, "Trần Thị Mai".into()), (BirthDate, "1960".into())]);
}

#[test]
fn a_name_wrapped_onto_the_next_line_is_one_mention() {
    let f = found(&["và Mẹ đẻ: Khuất Thị", "Bình, sinh năm 1963;"]);

    assert_has(&f, &[(Person, "Khuất Thị Bình"), (BirthDate, "1963")]);
}

#[test]
fn an_address_keeps_going_past_abbreviations_and_stops_at_the_sentence_end() {
    let f = found(&[
        "Địa chỉ: Thôn Đông, xã Tam Hưng, H. Thanh Oai, TP. Hà Nội.",
        "- Ông Nguyễn Văn B, sinh năm 1970 (vắng mặt);",
    ]);

    assert_eq!(
        f,
        [
            (Address, "Thôn Đông xã Tam Hưng H Thanh Oai TP Hà Nội".into()),
            (Person, "Nguyễn Văn B".into()),
            (BirthDate, "1970".into()),
        ]
    );
}

#[test]
fn birthplace_after_the_birth_year_and_lowercase_labels_are_addresses() {
    let f = found(&[
        "* Bị cáo: Trần Văn Cường, sinh năm 1990 tại xã Tân Lập, thành phố Hà Nội; nơi sinh và cư trú:",
        "thôn Đoài, xã Tân Lập, thành phố Hà Nội; nghề nghiệp: lao động tự do; con ông Trần Văn Dũng và bà",
        "Lê Thị Én; có vợ và 2 con;",
    ]);

    assert_eq!(
        f,
        [
            (Person, "Trần Văn Cường".into()),
            (BirthDate, "1990".into()),
            (Address, "xã Tân Lập thành phố Hà Nội".into()),
            (Address, "thôn Đoài xã Tân Lập thành phố Hà Nội".into()),
            (Person, "Trần Văn Dũng".into()),
            (Person, "Lê Thị Én".into()),
        ]
    );
}

#[test]
fn full_name_label_birth_date_and_a_label_broken_across_lines() {
    let f = found(&[
        "Họ và tên: Phạm Văn Giang, sinh ngày 05/06/2001; Nơi đăng ký thường",
        "trú: số 5 ngõ 10 phố Huế, phường Phố Huế, quận Hai Bà Trưng, Hà Nội.",
    ]);

    assert_eq!(
        f,
        [
            (Person, "Phạm Văn Giang".into()),
            (BirthDate, "05 06 2001".into()),
            (Address, "số 5 ngõ 10 phố Huế phường Phố Huế quận Hai Bà Trưng Hà Nội".into()),
        ]
    );
}

#[test]
fn identity_numbers_contacts_plates_accounts_and_companies() {
    let f = found(&[
        "CCCD số 001090012345 cấp ngày 01/02/2020, điện thoại 0912345678, email: hoang.long@gmail.com;",
        "điều khiển xe mô tô biển số 29A-123.45 chuyển tiền vào số tài khoản 1234567890 tại",
        "Công ty TNHH Thương mại Hoàng Long.",
    ]);

    assert_eq!(
        f,
        [
            (IdNumber, "001090012345".into()),
            (Contact, "0912345678".into()),
            (Contact, "hoang long gmail com".into()),
            (LicensePlate, "29A 123 45".into()),
            (BankAccount, "1234567890".into()),
            (Organization, "Công ty TNHH Thương mại Hoàng Long".into()),
        ]
    );
}

#[test]
fn fields_that_must_stay_visible_are_never_suggested() {
    let f = found(&[
        "Bản án số: 29/2025/HS-ST",
        "Ngày 29 tháng 9 năm 2025",
        "xét xử sơ thẩm vụ án hình sự thụ lý số: 09/2025/TLST-HS ngày 25 tháng 8 năm 2025",
        "Giới tính: Nam; Dân tộc: Kinh; Quốc tịch: Việt Nam; Tôn giáo: Không;",
        "Nghề nghiệp: Lao động tự do; Trình độ văn hoá: 9/12; Tiền án, tiền sự: Không.",
        "Bà Hiền, sinh năm 1980, cùng địa chỉ, là mẹ đẻ cháu.",
    ]);

    assert!(
        f.iter().all(|(t, _)| *t != Address),
        "'cùng địa chỉ' không phải địa chỉ: {f:?}"
    );
    assert!(
        f.iter().all(|(_, s)| !["Nam", "Kinh", "Việt Nam", "Không", "Lao động tự do", "9 12"].contains(&s.as_str())),
        "{f:?}"
    );
    assert!(f.iter().all(|(t, _)| *t != IdNumber && *t != Contact), "số bản án, thụ lý không phải Giấy tờ: {f:?}");
}

#[test]
fn names_that_look_like_label_words_without_diacritics_are_kept_whole() {
    let f = found(&[
        "Bị cáo: Nguyễn Thị Phương, sinh năm 1990; con ông Hồ Văn Trọng và bà Lê Thanh Huyền;",
        "Thư ký phiên tòa: Ông Trần Anh Quân.",
    ]);

    assert_has(
        &f,
        &[
            (Person, "Nguyễn Thị Phương"),
            (Person, "Hồ Văn Trọng"),
            (Person, "Lê Thanh Huyền"),
            (Person, "Trần Anh Quân"),
        ],
    );
}

#[test]
fn a_licence_plate_split_by_spaces_around_the_dash_is_caught_whole() {
    let f = found(&["điều khiển xe mô tô biển số 29H1 - 123.45 đi trên đường"]);

    assert_eq!(f, [(LicensePlate, "29H1 123 45".into())]);
}
