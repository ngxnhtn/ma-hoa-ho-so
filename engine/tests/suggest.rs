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
fn defendant_profile_yields_name_address_parents_and_detention_number() {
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
            (Address, "Thôn 1 xã Phúc Hòa huyện Phúc Thọ Nay thuộc xã Phúc Thọ thành phố Hà Nội"),
            (Person, "Khuất Thị Bình"),
            (IdNumber, "956G2 29B"),
        ],
    );
    assert_eq!(f.len(), 4, "không đề xuất gì khác: {f:?}");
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
            (Jurisdiction, "khu vực 10 Hà Nội".into()),
            (Person, "Lê Thị Hoa".into()),
        ]
    );
}

#[test]
fn labels_misread_by_ocr_still_trigger_and_tell_nothing_else() {
    let f = found(&[
        "lên gọi khác: Không; Trình dộ văn hoá: 9/12; lồ đề: Không có và Mẹ dẻ: Trần Thị Mai, sinh năm 1960;",
    ]);

    assert_eq!(f, [(Person, "Trần Thị Mai".into())]);
}

#[test]
fn a_name_wrapped_onto_the_next_line_is_one_mention() {
    let f = found(&["và Mẹ đẻ: Khuất Thị", "Bình, sinh năm 1963;"]);

    assert_has(&f, &[(Person, "Khuất Thị Bình")]);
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
            (Address, "xã Tân Lập thành phố Hà Nội".into()),
            (Address, "thôn Đoài xã Tân Lập thành phố Hà Nội".into()),
            (Person, "Trần Văn Dũng".into()),
            (Person, "Lê Thị Én".into()),
        ]
    );
}

#[test]
fn full_name_label_and_a_label_broken_across_lines() {
    let f = found(&[
        "Họ và tên: Phạm Văn Giang, sinh ngày 05/06/2001; Nơi đăng ký thường",
        "trú: số 5 ngõ 10 phố Huế, phường Phố Huế, quận Hai Bà Trưng, Hà Nội.",
    ]);

    assert_eq!(
        f,
        [
            (Person, "Phạm Văn Giang".into()),
            (Address, "số 5 ngõ 10 phố Huế phường Phố Huế quận Hai Bà Trưng Hà Nội".into()),
        ]
    );
}

#[test]
fn identity_numbers_contacts_plates_accounts_are_giay_to_and_companies_are_organizations() {
    let f = found(&[
        "CCCD số 001090012345 cấp ngày 01/02/2020, điện thoại 0912345678, email: hoang.long@gmail.com;",
        "điều khiển xe mô tô biển số 29A-123.45 chuyển tiền vào số tài khoản 1234567890 tại",
        "Công ty TNHH Thương mại Hoàng Long.",
    ]);

    assert_eq!(
        f,
        [
            (IdNumber, "001090012345".into()),
            (IdNumber, "0912345678".into()),
            (IdNumber, "hoang long gmail com".into()),
            (IdNumber, "29A 123 45".into()),
            (IdNumber, "1234567890".into()),
            (Organization, "Công ty TNHH Thương mại Hoàng Long".into()),
        ]
    );
}

#[test]
fn every_identifying_number_or_code_is_a_giay_to() {
    let f = found(&[
        "điện thoại 0912345678, email: hoang.long@gmail.com, số tài khoản 1234567890;",
        "xe biển số 29A-123.45, số khung: RLHJA3907JY123456; số máy: JA39E-0123456;",
        "điện thoại có IMEI: 356789012345678",
    ]);

    assert_eq!(
        f,
        [
            (IdNumber, "0912345678".into()),
            (IdNumber, "hoang long gmail com".into()),
            (IdNumber, "1234567890".into()),
            (IdNumber, "29A 123 45".into()),
            (IdNumber, "RLHJA3907JY123456".into()),
            (IdNumber, "JA39E 0123456".into()),
            (IdNumber, "356789012345678".into()),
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
    assert!(f.iter().all(|(t, _)| *t != IdNumber), "số bản án, thụ lý không phải Giấy tờ: {f:?}");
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

    assert_eq!(f, [(IdNumber, "29H1 123 45".into())]);
}

// --- Các trường hợp từ review ---

#[test]
fn a_name_at_a_line_end_does_not_swallow_the_label_starting_the_next_line() {
    let f = found(&[
        "Hội thẩm: Ông Nguyễn Văn Hùng",
        "Thư ký phiên tòa: Bà Lê Thị Mai",
        "Đại diện Viện kiểm sát: Bà Trần Thị Cúc",
        "Vợ: Lê Thị Dung",
        "CMND số 012345678",
    ]);

    assert_has(
        &f,
        &[(Person, "Nguyễn Văn Hùng"), (Person, "Lê Thị Mai"), (Person, "Trần Thị Cúc"), (Person, "Lê Thị Dung")],
    );
}

#[test]
fn a_surname_that_looks_like_a_label_without_diacritics_is_not_a_label() {
    let f = found(&["làm chứng: anh Võ Văn Kiệt, sinh năm 1980;"]);

    assert_has(&f, &[(Person, "Võ Văn Kiệt")]);
}

#[test]
fn gender_and_other_field_values_before_sinh_nam_are_not_names() {
    let f = found(&["Giới tính: Nam, sinh năm 1990; Dân tộc: Kinh, sinh năm 1991;"]);

    assert!(f.iter().all(|(t, _)| *t != Person), "{f:?}");
}

#[test]
fn sinh_nam_inside_other_words_is_not_a_birth_date() {
    let f = found(&["khoản nợ phát sinh năm 2019 và phát sinh ngày 12/5/2024; học sinh năm 2010"]);

    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn money_and_tax_codes_are_not_phone_numbers() {
    let f = found(&["số tiền 84.000.000.000 đồng và 0.912.345.678 đồng; mã số thuế 0101234567"]);

    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn numbers_split_by_ocr_spaces_are_caught_whole_after_their_cue() {
    let f = found(&[
        "CCCD số 001 090 012 345; điện thoại 0912 345 678, +84 912 345 678;",
        "STK 0451 0001 23456; biển số 29 A1 - 123.45; BKS: 30E1 234.56",
    ]);

    assert_eq!(
        f,
        [
            (IdNumber, "001 090 012 345".into()),
            (IdNumber, "0912 345 678".into()),
            (IdNumber, "84 912 345 678".into()),
            (IdNumber, "0451 0001 23456".into()),
            (IdNumber, "29 A1 123 45".into()),
            (IdNumber, "30E1 234 56".into()),
        ]
    );
}

#[test]
fn more_address_cues_and_one_field_per_line_layout() {
    let f = found(&[
        "Nơi ĐKHKTT: thôn Đông, xã Tam Hưng, huyện Thanh Oai, Hà Nội",
        "Chỗ ở hiện nay: số 12 ngõ 5 phố Huế, Hà Nội",
        "Quê quán: xã Yên Sở, Hà Nội",
        "Cư trú: Lô B2.05 chung cư Hòa Bình, phường Mai Dịch, Hà Nội.",
        "Địa chỉ: phòng 305 nhà A, Hà Nội.",
        "Nơi cư trú; thôn Bắc, xã Tân Lập, Hà Nội.",
    ]);

    assert_eq!(
        f,
        [
            (Address, "thôn Đông xã Tam Hưng huyện Thanh Oai Hà Nội".into()),
            (Address, "số 12 ngõ 5 phố Huế Hà Nội".into()),
            (Address, "xã Yên Sở Hà Nội".into()),
            (Address, "Lô B2 05 chung cư Hòa Bình phường Mai Dịch Hà Nội".into()),
            (Address, "phòng 305 nhà A Hà Nội".into()),
            (Address, "thôn Bắc xã Tân Lập Hà Nội".into()),
        ]
    );
}

#[test]
fn birthplace_after_birth_dates_written_in_words_or_with_spaces() {
    let f = found(&[
        "Họ tên: Lê Văn Tám; Sinh ngày 05 tháng 06 năm 2001 tại xã Yên Sở, Hà Nội;",
        "Bị can: Đỗ Văn Chín, sinh ngày 05 /06/ 1999;",
    ]);

    assert_eq!(
        f,
        [
            (Person, "Lê Văn Tám".into()),
            (Address, "xã Yên Sở Hà Nội".into()),
            (Person, "Đỗ Văn Chín".into()),
        ]
    );
}

#[test]
fn civil_case_parties_are_names() {
    let f = found(&["Nguyên đơn: Bà Phạm Thị Lan; Bị đơn: Ông Vũ Văn Hải."]);

    assert_eq!(f, [(Person, "Phạm Thị Lan".into()), (Person, "Vũ Văn Hải".into())]);
}

#[test]
fn company_names_keep_ampersands_and_numbers() {
    let f = found(&["ký hợp đồng với Công ty TNHH Thương mại & Dịch vụ Hoàng Long và Công ty Xây dựng Số 1."]);

    assert_eq!(
        f,
        [
            (Organization, "Công ty TNHH Thương mại Dịch vụ Hoàng Long".into()),
            (Organization, "Công ty Xây dựng Số 1".into()),
        ]
    );
}

#[test]
fn numbered_headings_in_capitals_are_not_names() {
    let f = found(&["1. VỀ TỘI DANH:", "3. Ủy Ban Nhân Dân xã đã xác nhận"]);

    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn a_licence_plate_wrapped_after_its_dash_is_caught_whole() {
    let f = found(&["điều khiển xe mô tô, biển kiểm soát 29H1-", "123.45 do người khác đứng tên"]);

    assert_eq!(f, [(IdNumber, "29H1 123 45".into())]);
}

// --- Khu vực của Tòa án, Viện kiểm sát (ticket 14): chỉ che địa danh ---

fn jurisdictions(f: &[(EntityType, String)]) -> Vec<&str> {
    f.iter().filter(|(t, _)| *t == Jurisdiction).map(|(_, s)| s.as_str()).collect()
}

fn people(f: &[(EntityType, String)]) -> Vec<&str> {
    f.iter().filter(|(t, _)| *t == Person).map(|(_, s)| s.as_str()).collect()
}

#[test]
fn only_the_location_after_a_court_or_procuracy_name_is_suggested() {
    let f = found(&[
        "TÒA ÁN NHÂN DÂN",
        "KHU VỰC 10- HÀ NỘI",
        "- Thư ký phiên tòa: Ông Tạ Ngọc Anh - Thư ký Tòa án nhân dân khu vực 10 - Hà Nội.",
        "- Đại diện Viện kiểm sát nhân dân Khu Vực 10- Hà Nội tham gia phiên tòa.",
    ]);

    assert_eq!(jurisdictions(&f), ["KHU VỰC 10 HÀ NỘI", "khu vực 10 Hà Nội", "Khu Vực 10 Hà Nội"]);
}

#[test]
fn a_court_without_a_location_is_not_suggested() {
    let f = found(&["theo quy định của Tòa án nhân dân tối cao và các Tòa án nhân dân"]);

    assert!(jurisdictions(&f).is_empty(), "{f:?}");
}

#[test]
fn a_court_province_wrapped_after_a_dash_is_covered() {
    let f = found(&["Viện kiểm sát nhân dân khu vực 10 -", "Hà Nội truy tố bị cáo."]);

    assert_eq!(f, [(Jurisdiction, "khu vực 10 Hà Nội".into())]);
}

#[test]
fn a_court_header_beside_the_national_motto_has_its_location_line_covered() {
    // Bản scan thật: OCR đọc hai cột tiêu đề thành cùng một dòng.
    let f = found(&["TÒA ÁN NHÂN DÂN CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM", "KHU VỰC 10- HÀ NỘI Độc lập - Tự do - Hạnh phúc"]);

    assert_eq!(jurisdictions(&f), ["KHU VỰC 10 HÀ NỘI"]);
}

#[test]
fn court_locations_are_covered_whole_in_other_spellings() {
    let cases: &[(&[&str], &str)] = &[
        (&["Tòa án nhân dân khu vực 10, thành phố Hà Nội xét xử"], "khu vực 10 thành phố Hà Nội"),
        (&["Viện kiểm sát nhân dân khu vực 10", "Hà Nội truy tố"], "khu vực 10 Hà Nội"),
        (&["Viện kiểm sát nhân dân huyện Châu Đức, tỉnh Bà Rịa - Vũng Tàu truy tố"], "huyện Châu Đức tỉnh Bà Rịa Vũng Tàu"),
        (&["TÒA ÁN NHÂN DÂN HUYỆN", "GIA LÂM"], "HUYỆN GIA LÂM"),
        (&["chuyển TAND TP. Bắc Ninh để"], "TP Bắc Ninh"),
    ];
    for (lines, expected) in cases {
        assert_eq!(jurisdictions(&found(lines)), [*expected], "{lines:?}");
    }
}

#[test]
fn every_dash_ocr_reads_between_the_khu_vuc_number_and_the_province_keeps_the_province_covered() {
    let cases: &[(&[&str], &str)] = &[
        (&["Viện kiểm sát nhân dân khu vực 10 — Hà Nội tham gia"], "khu vực 10 Hà Nội"),
        (&["tại trụ sở Tòa án nhân dân khu vực 10—", "Hà Nội xét xử"], "khu vực 10 Hà Nội"),
        (&["Viện kiểm sát nhân dân khu vực 10 —- Hà Nội"], "khu vực 10 Hà Nội"),
        (&["Viện kiểm sát nhân dân khu vực 10 —.", "Hà Nội truy tố"], "khu vực 10 Hà Nội"),
        (&["Đại diện Viện kiểm sát nhân dân kbu vực 10 – Hà Nội"], "kbu vực 10 Hà Nội"),
    ];
    for (lines, expected) in cases {
        assert_eq!(jurisdictions(&found(lines)), [*expected], "{lines:?}");
    }
}

#[test]
fn places_after_civil_judgment_enforcement_offices_are_jurisdictions() {
    let f = found(&[
        "Chi cục Thi hành án dân sự khu vực 10 - Hà Nội thi hành; Chi cục THADS huyện Gia Lâm nhận;",
        "- Phòng Thi hành án dân sự khu vực 3 - Bắc Ninh;",
    ]);

    assert_eq!(jurisdictions(&f), ["khu vực 10 Hà Nội", "huyện Gia Lâm", "khu vực 3 Bắc Ninh"]);
}

#[test]
fn agency_names_misread_by_ocr_still_mark_their_location() {
    // Các cách OCR đọc lệch gặp trong Tài liệu mẫu (Nơi nhận, tiêu đề).
    let cases: &[(&[&str], &str)] = &[
        (&["- VK&ND Khu vực 10 - Hà Nội;"], "Khu vực 10 Hà Nội"),
        (&["- Chi cục T.H.A Khu Vực 10 - Hà Nội;"], "Khu Vực 10 Hà Nội"),
        (&["- Phòng THAHS KV 10 - Hà Nội;"], "KV 10 Hà Nội"),
        (&["ÒA ÁN NHÂN DẦN KHU VỰC 10- HÀ NỘI"], "KHU VỰC 10 HÀ NỘI"),
    ];
    for (lines, expected) in cases {
        assert_eq!(jurisdictions(&found(lines)), [*expected], "{lines:?}");
    }
    // "tha" viết thường là chữ thường ngày, không phải Thi hành án.
    assert!(jurisdictions(&found(&["bị cáo được tha về xã Phú Minh"])).is_empty());
}

#[test]
fn a_province_name_ends_the_place_even_when_the_next_column_is_capitalized() {
    // Nơi nhận (cột trái) và chữ ký (cột phải) OCR đọc thành một dòng.
    let f = found(&["- TAND TP Hà Nội THẩm phán + Chủ toạ phiên toà", "- VKSND khu vực 10 - Hà Nội Chủ Toạ"]);

    assert_eq!(jurisdictions(&f), ["khu vực 10 Hà Nội"]);
}

#[test]
fn an_abbreviated_agency_in_the_text_does_not_reach_a_place_on_the_next_line() {
    // Chỉ dòng tiêu đề mở đầu bằng tên cơ quan mới lấy địa danh ở đầu dòng sau.
    let f = found(&["Kết luận của VKSND, cơ quan", "huyện Gia Lâm khởi tố."]);

    assert!(jurisdictions(&f).is_empty(), "{f:?}");
}

#[test]
fn places_after_criminal_judgment_enforcement_offices_are_jurisdictions() {
    let f = found(&["- Phòng THAHS khu vực 10 - Hà Nội;", "Cơ quan Thi hành án hình sự Công an huyện Gia Lâm;"]);

    assert_eq!(jurisdictions(&f), ["khu vực 10 Hà Nội", "huyện Gia Lâm"]);
}

#[test]
fn places_after_police_investigators_detention_and_peoples_committees_are_jurisdictions() {
    let f = found(&[
        "bị Công an xã Phú Minh bắt giữ; Ủy ban nhân dân xã Tân Lập xác nhận; Cơ quan Cảnh sát điều tra",
        "Công an huyện Gia Lâm khởi tố; UBND phường Phố Huế; tạm giữ tại Nhà tạm giữ Công an quận Hai Bà Trưng.",
    ]);

    assert_eq!(
        jurisdictions(&f),
        ["xã Phú Minh", "xã Tân Lập", "huyện Gia Lâm", "phường Phố Huế", "quận Hai Bà Trưng"]
    );
}

#[test]
fn places_after_security_investigators_detention_camps_and_military_bodies_are_jurisdictions() {
    let f = found(&[
        "Cơ quan An ninh điều tra Công an huyện Đông Anh; Trại tạm giam Công an thành phố Thủ Đức;",
        "Cơ quan điều tra hình sự khu vực 1 Quân khu 7; Viện kiểm sát quân sự khu vực 31; Tòa án quân sự",
        "khu vực 1 Quân khu 7 xét xử; Cơ quan điều tra hình sự Quân khu 7.",
    ]);

    assert_eq!(jurisdictions(&f), ["huyện Đông Anh", "thành phố Thủ Đức", "khu vực 1", "khu vực 31", "khu vực 1"]);
}

#[test]
fn a_person_named_right_after_a_commune_police_title_is_not_a_place() {
    let f = found(&[
        "anh Công an xã Lê Văn Hùng đến; Trưởng Công an xã Nguyễn Thị Hoa ký; Công an phường Trần Phú xác nhận.",
    ]);

    assert_eq!(jurisdictions(&f), ["phường Trần Phú"]);
}

#[test]
fn a_province_one_letter_away_from_cong_an_is_not_an_agency() {
    let f = found(&["bị cáo về tỉnh Long An huyện Đức Hòa sinh sống"]);

    assert!(jurisdictions(&f).is_empty(), "{f:?}");
}

#[test]
fn an_agency_name_without_a_level_and_place_after_it_is_not_a_jurisdiction() {
    let f = found(&[
        "anh Công an xã đến; ông Chủ tịch UBND ký; học Trường THCS Phú Minh; tạo công ăn việc làm cho xã viên;",
        "Cơ quan điều tra Viện kiểm sát nhân dân tối cao; Công an tỉnh Bắc Ninh; UBND thành phố Hà Nội.",
    ]);

    assert!(jurisdictions(&f).is_empty(), "{f:?}");
}

#[test]
fn banks_are_organizations_whole_with_their_branch() {
    let f = found(&[
        "chuyển vào tài khoản tại Ngân hàng TMCP Ngoại thương Việt Nam chi nhánh Gia Lâm; bị cáo vay ngân hàng",
        "để mua xe; vay Ngân hàng Nông nghiệp và Phát triển nông thôn Việt Nam chi nhánh huyện Gia Lâm.",
    ]);

    let orgs: Vec<&str> = f.iter().filter(|(t, _)| *t == Organization).map(|(_, s)| s.as_str()).collect();
    assert_eq!(
        orgs,
        [
            "Ngân hàng TMCP Ngoại thương Việt Nam chi nhánh Gia Lâm",
            "Ngân hàng Nông nghiệp và Phát triển nông thôn Việt Nam chi nhánh huyện Gia Lâm",
        ]
    );
    assert!(jurisdictions(&f).is_empty(), "chi nhánh ngân hàng không phải Khu vực: {f:?}");
}

#[test]
fn a_capitalised_or_numbered_bank_branch_is_kept_whole_and_the_state_bank_is_not_an_organization() {
    let f = found(&[
        "Ngân hàng TMCP Công thương Việt Nam Chi nhánh Gia Lâm; Ngân hàng TMCP Đầu tư và Phát triển Việt Nam -",
        "chi nhánh Sở giao dịch 1; theo quy định của Ngân hàng Nhà nước Việt Nam.",
    ]);

    let orgs: Vec<&str> = f.iter().filter(|(t, _)| *t == Organization).map(|(_, s)| s.as_str()).collect();
    assert_eq!(
        orgs,
        [
            "Ngân hàng TMCP Công thương Việt Nam Chi nhánh Gia Lâm",
            "Ngân hàng TMCP Đầu tư và Phát triển Việt Nam chi nhánh Sở giao dịch 1",
        ]
    );
}

#[test]
fn an_address_right_after_an_organization_name_stays_an_address() {
    let f = found(&["Công ty TNHH Bình Minh thôn 5 xã Phú Minh, huyện Gia Lâm"]);

    assert_has(&f, &[(Organization, "Công ty TNHH Bình Minh"), (Address, "thôn 5 xã Phú Minh huyện Gia Lâm")]);
}

#[test]
fn places_named_on_their_own_in_the_narrative_are_not_jurisdictions() {
    let f = found(&[
        "ông không có mặt ở thị xã Sơn Tây; bị cáo đến xã Tân Lập (nay là xã Phúc Thọ) rồi về huyện Ba Vì, Hà Nội.",
        "Xã Phú Minh xác nhận; đến TP Bắc Ninh rồi về khu vực 10 - Hà Nội.",
    ]);

    assert!(jurisdictions(&f).is_empty(), "{f:?}");
}

#[test]
fn provincial_places_standing_alone_are_not_suggested() {
    let f = found(&[
        "kháng cáo lên Tòa án nhân dân thành phố Hà Nội; VKSND tỉnh Bắc Ninh; TAND TP. Hồ Chí Minh; chuyển TAND TP.HCM;",
        "TÒA ÁN NHÂN DÂN TỈNH",
        "BẮC NINH",
        "Công an tỉnh Bà Rịa - Vũng Tàu; Trại tạm giam số 01- Công an thành phố Hà Nội; về thành phố Hà Nôl.",
        "TAND TP Hà Nội Quyết định; CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM",
    ]);

    assert!(jurisdictions(&f).is_empty(), "{f:?}");
}

#[test]
fn birth_dates_are_left_for_the_user_but_the_birthplace_after_them_is_an_address() {
    let f = found(&[
        "Bị cáo: Trần Văn Cường, sinh năm 1990 tại xã Tân Lập, thành phố Hà Nội; Sinh ngày 05/06/2001;",
    ]);

    assert_eq!(f, [(Person, "Trần Văn Cường".into()), (Address, "xã Tân Lập thành phố Hà Nội".into())]);
}

#[test]
fn document_numbers_after_so_are_suggested() {
    let f = found(&[
        "Bản án số: 123/2025/HS-ST",
        "Ngày 05 tháng 6 năm 2025, xét xử sơ thẩm vụ án hình sự thụ lý số 45/2025/TLST - HS ngày",
        "01 tháng 4 năm 2025, theo Quyết định đưa vụ án ra xét xử số: 50/2025/QĐXXST-HS ngày",
        "15/5/2025; Bản cáo trạng số 30/CT - VKS-HS ngày 10/4/2025; Quyết định số 15 ngày 02/3/2025;",
        "biên bản giao nhận vật chứng, tài liệu số: 12/2025/",
        "BB-THADS ngày 3/3/2025.",
    ]);

    let numbers: Vec<&str> = f.iter().filter(|(t, _)| *t == DocumentNumber).map(|(_, s)| s.as_str()).collect();
    assert_eq!(numbers, ["123 2025 HS ST", "45 2025 TLST HS", "50 2025 QĐXXST HS", "30 CT VKS HS", "15", "12 2025 BB THADS"]);
    assert_eq!(f.len(), numbers.len(), "ngày tháng không bị đề xuất: {f:?}");
}

#[test]
fn house_numbers_and_numbered_places_are_not_document_numbers() {
    let f = found(&["đến số 12/3 phố Huế; giam tại Trại tạm giam số 01- Công an tỉnh; xếp thứ 2 trong số 5 người"]);

    assert!(!f.iter().any(|(t, _)| *t == DocumentNumber), "{f:?}");
}

#[test]
fn addresses_in_the_narrative_without_a_residence_label_are_caught() {
    let f = found(&[
        "bán ma túy tại nhà văn hoá thôn Phú Mỹ, xã Tân Lập, huyện Đan Phượng; đến ngõ 12 phố Huế thì bị bắt;",
        "Ông Lê Văn Hai, sinh năm 19(86 tại: xóm 3, thị trấn Phùng, huyện Đan Phượng; có địa chỉ tại xã Hồng Hà,",
        "thành phố Bắc Ninh. Cháu ở tại thôn 5, xã Yên Sở. Họp ở tổ Công tác.",
    ]);

    assert_has(
        &f,
        &[
            (Address, "thôn Phú Mỹ xã Tân Lập huyện Đan Phượng"),
            (Address, "ngõ 12 phố Huế"),
            (Address, "xóm 3 thị trấn Phùng huyện Đan Phượng"),
            (Address, "xã Hồng Hà thành phố Bắc Ninh"),
            (Address, "thôn 5 xã Yên Sở"),
        ],
    );
    assert!(!f.iter().any(|(_, s)| s.contains("Công tác")), "{f:?}");
}

#[test]
fn plates_after_bien_kiem_soat_so_or_a_misread_cue_are_caught() {
    let f = found(&["xe mô tô biển kiểm soát số 29-", "B1 234.56 và xe biển klểm soát 30A - 123.45 đã"]);

    assert_has(&f, &[(IdNumber, "29 B1 234 56"), (IdNumber, "30A 123 45")]);
}

#[test]
fn a_name_written_against_its_nickname_bracket_stops_before_the_bracket() {
    // OCR dính "(tên" vào chữ cuối của họ tên: giá trị phải đúng họ tên để Lan
    // truyền tìm được các Lần nhắc khác.
    let f = found(&[
        "Bị cáo Phạm Văn Bách(tên thường gọi: Bin), sinh năm 1990;",
        "Tuyên bố: Bị cáo Trần Thị Hoa(tên gọi khác: Hà) phạm tội.",
    ]);

    let people = people(&f);
    assert!(people.contains(&"Phạm Văn Bách") && people.contains(&"Trần Thị Hoa"), "{people:?}");
    assert!(!people.iter().any(|p| p.contains("tên")), "{people:?}");
}

#[test]
fn a_capitalised_term_of_address_opening_a_full_name_is_not_part_of_it() {
    let f = found(&["Người làm chứng: Anh Nguyễn Văn Trường, sinh năm 1990; Chị Lê Thị Hoa đã khai."]);

    assert_eq!(people(&f), ["Nguyễn Văn Trường", "Lê Thị Hoa"]);
}

#[test]
fn a_comrade_named_in_a_signature_is_a_person() {
    let f = found(&["Biên bản có chữ ký của đồng chí Nguyễn Văn An —— cán bộ Công an xã Phú Minh."]);

    assert_eq!(people(&f), ["Nguyễn Văn An"]);
}

#[test]
fn a_name_before_a_dash_and_an_official_title_is_a_person() {
    let f = found(&[
        "có chữ ký và tên của Giám định viên",
        "Lê Thị Hoa -- giám định viên, phòng 5 —— Công an thành phố Hà Nội; Trần Văn Bình - Cán bộ điều tra.",
        "Thẩm phán - Chủ tọa phiên tòa",
        // Địa danh mang tên người trước chức danh: không phải người.
        "xác nhận của Công an phường Trần Phú - Trưởng Công an phường; UBND phố Lê Lợi - Phó Chủ tịch.",
    ]);

    assert_eq!(people(&f), ["Lê Thị Hoa", "Trần Văn Bình"]);
}

#[test]
fn headings_provinces_and_place_names_before_a_dash_are_not_people() {
    let f = found(&[
        "KT. CHÁNH ÁN - PHÓ CHÁNH ÁN",
        "Viện kiểm sát nhân dân Hà Nội - Kiểm sát viên",
        "ngã tư giao nhau giữa Lê Lợi - Phố Huế",
    ]);

    assert!(people(&f).is_empty(), "{f:?}");
}

#[test]
fn a_term_of_address_inside_a_place_name_is_not_a_person() {
    let f = found(&["sinh tại huyện Anh Sơn, tỉnh Nghệ An; trú tại xã Cô Tô; làm việc ở xã Bà Điểm."]);

    assert!(people(&f).is_empty(), "{f:?}");
}

#[test]
fn anh_as_a_middle_name_does_not_start_a_new_name() {
    let f = found(&["Lời khai của Nguyễn Anh Tuấn."]);

    assert!(people(&f).is_empty(), "{f:?}");
}

#[test]
fn a_name_after_a_colon_closing_an_agency_and_place_is_a_person() {
    let f = found(&[
        "có chữ ký của bị cáo và của công an xã Phú Minh: Nguyễn Văn An; 01 (một) điện thoại.",
        "- Đại diện Viện kiểm sát nhân dân khu vực 10: Lê Thị Hoa;",
        // Đơn vị của cơ quan không phải tên người.
        "Nơi nhận: Công an thành phố Hà Nội: - Phòng Thi hành án dân sự khu vực 3; Cục Cảnh sát; Đội Điều tra.",
    ]);

    assert_eq!(people(&f), ["Nguyễn Văn An", "Lê Thị Hoa"]);
}

#[test]
fn people_mentioned_only_in_the_narrative_are_caught() {
    let f = found(&[
        "ngày 12/3/2025, anh Tuấn gọi điện cho chị Nguyễn Thị Hoa; bị cáo đưa cho cháu Lê Văn Minh và ông Hùng",
        "số tiền 5.000.000 đồng. Tài khoản có tên là “Trần Văn Bảy” và người đàn ông tên Sơn. Giám định viên: Phạm",
        "Văn Long; Điều tra viên Đỗ Minh Quân ký.",
    ]);

    assert_has(
        &f,
        &[
            (Person, "Tuấn"),
            (Person, "Nguyễn Thị Hoa"),
            (Person, "Lê Văn Minh"),
            (Person, "Hùng"),
            (Person, "Trần Văn Bảy"),
            (Person, "Sơn"),
            (Person, "Phạm Văn Long"),
            (Person, "Đỗ Minh Quân"),
        ],
    );
}

#[test]
fn kinship_words_not_followed_by_a_name_in_the_same_sentence_suggest_nothing() {
    let f = found(&["anh em trong nhà đưa cho anh. Ngày hôm sau bà con đến; tên gọi khác: không; đổi tên Công ty"]);

    assert!(!f.iter().any(|(t, _)| *t == Person), "{f:?}");
}


#[test]
fn a_comma_read_as_a_full_stop_and_a_place_name_wrapped_onto_the_next_line_stay_in_one_mention() {
    let f = found(&[
        "sinh năm 1990; nơi cư trú: thôn Đông. xã Tân Lập, thành phố Hà",
        "Nội; Chi cục THADS huyện Gia Lâm, T. Hà",
        "Nam thi hành; Tòa án nhân dân khu vực 10 - Hà",
        "Nội xét xử.",
    ]);

    assert_has(
        &f,
        &[
            (Address, "thôn Đông xã Tân Lập thành phố Hà Nội"),
            (Jurisdiction, "huyện Gia Lâm T Hà Nam"),
            (Jurisdiction, "khu vực 10 Hà Nội"),
        ],
    );
}

#[test]
fn kv_is_khu_vuc_in_the_recipient_list() {
    let f = found(&["- VKSND KV 10 - Hà Nội;", "- Chi cục THADS KV 10 - Hà Nội;"]);

    assert_eq!(jurisdictions(&f), ["KV 10 Hà Nội", "KV 10 Hà Nội"]);
}

#[test]
fn numbers_of_public_legal_documents_are_not_document_numbers() {
    let f = found(&[
        "theo Nghị quyết số 326/2016/UBTVQH14 ngày 30/12/2016 của Ủy ban thường vụ Quốc hội; Thông tư liên tịch",
        "số 01/2017/TTLT-BCA ngày 5/5/2017; Nghị định số 100/2019/NĐ-CP; Quyết định số 12/2025/QĐ-XXST ngày 1/2/2025",
    ]);

    let numbers: Vec<&str> = f.iter().filter(|(t, _)| *t == DocumentNumber).map(|(_, s)| s.as_str()).collect();
    assert_eq!(numbers, ["12 2025 QĐ XXST"]);
}

#[test]
fn review_cases_birthplace_after_a_comma_and_names_at_sentence_start() {
    let f = found(&[
        "Ông Hùng, sinh năm 1990, tại xã Tân Lập, thành phố Hà Nội; Bà Lan khai.",
        "Bị bắt ở huyện Châu Đức, Bà Rịa - Vũng Tàu. Xã Phú Minh xác nhận; đến TP Bắc Ninh rồi về khu vực 10 - Hà Nội.",
    ]);

    assert_has(
        &f,
        &[
            (Person, "Hùng"),
            (Address, "xã Tân Lập thành phố Hà Nội"),
            (Person, "Lan"),
        ],
    );
    // Địa danh đứng riêng trong thân bài không phải Khu vực.
    assert!(jurisdictions(&f).is_empty(), "{f:?}");
}

#[test]
fn titles_institutions_and_places_after_a_kinship_word_are_not_names() {
    let f = found(&["anh Công an xã; ông Chủ tịch UBND; bà Thẩm phán; em Hà Nội; ông Giám đốc; Ông Trưởng phòng"]);

    assert!(!f.iter().any(|(t, _)| *t == Person), "{f:?}");
}

#[test]
fn so_may_followed_by_a_phone_number_is_a_single_giay_to() {
    let f = found(&["gọi vào số máy 0912345678 của bị cáo"]);

    assert_eq!(f, [(IdNumber, "0912345678".into())]);
}

#[test]
fn a_full_name_after_ong_at_a_line_end_is_caught_but_a_lone_capital_word_is_not() {
    let f = found(&["Thư ký phiên tòa: Ông", "Nguyễn Văn Bình. Có mặt Bà", "Điều 51 Bộ luật Hình sự; con ông: Lê Văn Cả;"]);

    let people: Vec<&str> = f.iter().filter(|(t, _)| *t == Person).map(|(_, s)| s.as_str()).collect();
    assert_eq!(people, ["Nguyễn Văn Bình", "Lê Văn Cả"]);
}
