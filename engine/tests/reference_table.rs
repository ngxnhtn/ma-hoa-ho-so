//! Bảng đối chiếu: Nhãn và Giá trị gốc của mọi Thực thể, xuất riêng ra XLSX, CSV, TXT.

mod common;

use common::*;
use engine::{Case, EntityType::*, ReferenceRow};

/// Hồ sơ giả: hai người (một Giữ lại), một địa chỉ, một Thực thể Loại Khác có Tên loại.
fn case() -> Case {
    let mut case = Case::empty();
    let text = lines_doc(&[&[
        "Bị cáo Nguyễn Văn An, trú tại thôn 1, xã Phúc Hòa; học tại THCS Phú Minh;",
        "Nguyễn Văn An khai; Thẩm phán Lê Văn Công; bị hại Trần Thị Bình đến.",
    ]]);
    case.add_document("ban-an.pdf", text).unwrap();
    add_entity(&mut case, "Nguyễn Văn An", Person);
    add_entity(&mut case, "thôn 1, xã Phúc Hòa", Address);
    let school = add_entity(&mut case, "THCS Phú Minh", Other);
    case.set_category(school, "Trường học").unwrap();
    let judge = add_entity(&mut case, "Lê Văn Công", Person);
    case.set_kept(judge, true).unwrap();
    add_entity(&mut case, "Trần Thị Bình", Person);
    case
}

#[test]
fn the_table_lists_every_entity_in_the_entity_list_order_and_kept_ones_have_no_label() {
    let case = case();

    let table = case.reference_table("ban-an.pdf");

    assert_eq!(table.case_name, "ban-an.pdf");
    let shown: Vec<(Option<&str>, &str)> = table.rows.iter().map(|r| (r.label.as_deref(), r.value.as_str())).collect();
    let listed: Vec<(Option<String>, String)> = case.entities().into_iter().map(|e| (e.label, e.value)).collect();
    let listed: Vec<(Option<&str>, &str)> = listed.iter().map(|(l, v)| (l.as_deref(), v.as_str())).collect();
    assert_eq!(shown, listed, "thứ tự như danh sách Thực thể");

    let row = |v: &str| table.rows.iter().find(|r| r.value == v).unwrap();
    assert_eq!(
        *row("Nguyễn Văn An"),
        ReferenceRow {
            label: Some("Người #1".into()),
            entity_type: Person,
            category: None,
            role: None,
            value: "Nguyễn Văn An".into(),
            kept: false,
            mentions: 2,
            documents: vec!["ban-an.pdf".into()],
        }
    );
    assert_eq!(row("THCS Phú Minh").label.as_deref(), Some("Trường học #1"));
    assert_eq!(row("THCS Phú Minh").category.as_deref(), Some("Trường học"));
    assert_eq!((row("Lê Văn Công").label.as_deref(), row("Lê Văn Công").kept), (None, true));
}

#[test]
fn csv_starts_with_a_utf8_bom_for_excel_and_quotes_values_with_commas_or_quotes() {
    let mut table = case().reference_table("ban-an.pdf");
    table.rows[0].value = "Nguyễn Văn \"Tý\" An".into();

    let bytes = table.to_csv();

    assert!(bytes.starts_with(&[0xEF, 0xBB, 0xBF]), "BOM UTF-8");
    let text = String::from_utf8(bytes[3..].to_vec()).unwrap();
    let lines: Vec<&str> = text.split("\r\n").collect();
    assert_eq!(lines[0], "Tên nhãn,Nhãn che,Nhãn che tự đặt,Vai trò,Giá trị gốc,Giữ lại,Số Lần nhắc");
    assert!(lines.contains(&"Người #1,Tên người,,,\"Nguyễn Văn \"\"Tý\"\" An\",,2"), "{lines:?}");
    assert!(lines.contains(&"Địa chỉ #1,Địa chỉ,,,\"thôn 1, xã Phúc Hòa\",,1"), "{lines:?}");
    assert!(lines.contains(&"Trường học #1,Khác,Trường học,,THCS Phú Minh,,1"), "{lines:?}");
    assert!(lines.contains(&",Tên người,,,Lê Văn Công,Có,1"), "{lines:?}");
}

#[test]
fn csv_cells_that_excel_would_run_as_formulas_are_kept_as_text() {
    // Chữ OCR là dữ liệu từ bên ngoài: không để Excel chạy nó như công thức.
    let mut table = case().reference_table("ban-an.pdf");
    table.rows[0].value = "=HYPERLINK(\"http://x\")".into();
    table.rows[1].value = "-Hà Nội".into();
    table.rows[2].value = "@SUM(A1)".into();

    let text = String::from_utf8(table.to_csv()).unwrap();

    assert!(text.contains(",\"'=HYPERLINK(\"\"http://x\"\")\","), "{text}");
    assert!(text.contains(",'-Hà Nội,"), "{text}");
    assert!(text.contains(",'@SUM(A1),"), "{text}");
}

#[test]
fn csv_formulas_are_kept_as_text_where_a_semicolon_or_new_line_starts_a_cell() {
    // Excel đặt khu vực Việt Nam tách cột bằng ";", không biết ngoặc kép giữa ô: phần
    // sau ";" hay sau xuống dòng cũng là đầu một ô.
    let mut table = case().reference_table("ban-an.pdf");
    table.rows[0].value = "thôn 1;=HYPERLINK(\"http://x\")".into();
    table.rows[1].value = "xóm 2\n+1+1".into();

    let text = String::from_utf8(table.to_csv()).unwrap();

    assert!(text.contains("thôn 1;'=HYPERLINK("), "{text}");
    assert!(text.contains("xóm 2\n'+1+1"), "{text}");
    assert!(!text.contains(";="), "{text}");
}

#[test]
fn xlsx_reads_back_with_the_vietnamese_text_intact_and_counts_as_numbers() {
    use calamine::{Data, Reader, Xlsx};
    let bytes = case().reference_table("ban-an.pdf").to_xlsx().unwrap();

    let mut book: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let sheet = book.worksheet_range_at(0).unwrap().unwrap();

    let text = |c: &Data| match c {
        Data::String(s) => s.clone(),
        Data::Float(f) => format!("{f}"),
        Data::Int(i) => i.to_string(),
        Data::Empty => String::new(),
        other => panic!("ô lạ {other:?}"),
    };
    let rows: Vec<Vec<String>> = sheet.rows().map(|r| r.iter().map(text).collect()).collect();
    assert_eq!(rows[0], ["Tên nhãn", "Nhãn che", "Nhãn che tự đặt", "Vai trò", "Giá trị gốc", "Giữ lại", "Số Lần nhắc"]);
    assert!(rows.contains(&["Địa chỉ #1", "Địa chỉ", "", "", "thôn 1, xã Phúc Hòa", "", "1"].map(String::from).to_vec()), "{rows:?}");
    assert!(rows.contains(&["", "Tên người", "", "", "Lê Văn Công", "Có", "1"].map(String::from).to_vec()), "{rows:?}");
    let an = sheet.rows().find(|r| text(&r[4]) == "Nguyễn Văn An").unwrap();
    assert_eq!(an[6], Data::Float(2.0), "số Lần nhắc là số");
}

#[test]
fn the_format_comes_from_the_file_extension_and_the_default_name_sits_beside_the_document() {
    use engine::{TableFormat, reference_table_path};
    use std::path::Path;

    assert_eq!(TableFormat::from_path(Path::new("/a/b.XLSX")), Some(TableFormat::Xlsx));
    assert_eq!(TableFormat::from_path(Path::new("/a/b.csv")), Some(TableFormat::Csv));
    assert_eq!(TableFormat::from_path(Path::new("/a/b.txt")), Some(TableFormat::Txt));
    assert_eq!(TableFormat::from_path(Path::new("/a/b.pdf")), None);
    assert_eq!(
        reference_table_path(Path::new("/hs/ban-an 12.pdf"), TableFormat::Csv),
        Path::new("/hs/ban-an 12_doi-chieu.csv")
    );
}

#[test]
fn the_redacted_output_of_the_same_case_leaks_none_of_the_redacted_values_in_the_table() {
    use engine::PersonRedaction;
    let engine = engine();
    let (pdf, text) = text_pdf_with_text(&[&["Bị cáo Nguyễn Văn An trú tại thôn Đông xã Phúc Hòa", "Thẩm phán Lê Minh Công"]]);
    // Cả hai cách che Người; mặc định của app là Che Tên gọi (họ, tên đệm cố ý để lại).
    for style in [PersonRedaction::FullName, PersonRedaction::GivenName] {
        let mut case = Case::new(text.clone());
        case.set_person_redaction(style);
        add_entity(&mut case, "Nguyễn Văn An", Person);
        add_entity(&mut case, "thôn Đông xã Phúc Hòa", Address);
        let judge = add_entity(&mut case, "Lê Minh Công", Person);
        case.set_kept(judge, true).unwrap();

        let table = case.reference_table("ban-an.pdf");
        let out = engine.redact(&load(&engine, &pdf), &case.redaction_plan(&[])).unwrap();

        let copied = engine.page_text(&load(&engine, &out), 0).unwrap();
        let redacted: Vec<_> = table.rows.iter().filter(|r| !r.kept).collect();
        assert_eq!(redacted.len(), 2, "{style:?}");
        for row in redacted {
            assert!(!copied.contains(&row.value), "{style:?}: lộ {:?} trong {copied:?}", row.value);
        }
        // Tên gọi luôn bị che; Che cả họ tên thì cả họ, tên đệm cũng vậy.
        let hidden: &[&str] =
            if style == PersonRedaction::FullName { &["Nguyễn", "Văn", "An", "Đông", "Phúc", "Hòa"] } else { &["An", "Đông", "Phúc", "Hòa"] };
        for word in hidden {
            assert!(!copied.split_whitespace().any(|w| w == *word), "{style:?}: lộ {word:?} trong {copied:?}");
        }
        assert!(copied.contains("Lê Minh Công"), "Giữ lại thì vẫn đọc được: {copied:?}");
    }
}

#[test]
fn txt_has_one_readable_line_per_entity() {
    let text = String::from_utf8(case().reference_table("ban-an.pdf").to_txt()).unwrap();

    let lines: Vec<&str> = text.split("\r\n").collect();
    assert_eq!(lines[..2], ["Bảng đối chiếu: ban-an.pdf", ""]);
    for expected in [
        "Người #1: Nguyễn Văn An (Tên người, 2 Lần nhắc)",
        "Địa chỉ #1: thôn 1, xã Phúc Hòa (Địa chỉ, 1 Lần nhắc)",
        "Trường học #1: THCS Phú Minh (Khác: Trường học, 1 Lần nhắc)",
        "(Giữ lại) Lê Văn Công (Tên người, 1 Lần nhắc)",
    ] {
        assert!(lines.contains(&expected), "thiếu {expected:?} trong {lines:?}");
    }
}
