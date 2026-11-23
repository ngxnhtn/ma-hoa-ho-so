//! Che Tên gọi: mỗi Lần nhắc của Người chỉ bị che Tên gọi, họ và tên đệm vẫn
//! đọc được ("Phạm Văn Bách" → "Phạm Văn B").

mod common;

use common::{add_entity, lines_doc};
use engine::{Case, EntityType, PersonRedaction};

fn case(lines: &[&str]) -> Case {
    Case::new(lines_doc(&[lines]))
}

fn labels(case: &Case) -> Vec<String> {
    case.entities().into_iter().filter_map(|e| e.label).collect()
}

/// Lớp chữ của Bản đã che, các từ nối bằng dấu cách.
fn text_layer(case: &Case) -> String {
    let plan = case.redaction_plan(&[]);
    let text = plan.text.expect("có lớp chữ");
    text.pages[0].words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")
}

/// Các từ OCR mà Vùng che phủ lên (dù chỉ một phần).
fn covered_words(case: &Case, doc: &engine::DocumentText) -> Vec<String> {
    let plan = case.redaction_plan(&[]);
    doc.pages[0]
        .words
        .iter()
        .filter(|w| plan.regions.iter().any(|r| w.bbox.intersects(&r.region.rect)))
        .map(|w| w.text.clone())
        .collect()
}

#[test]
fn only_the_given_name_is_covered_and_labelled_with_its_initial() {
    let lines = ["bị cáo Phạm Văn Bách sinh năm 1990"];
    let mut case = case(&lines);
    add_entity(&mut case, "Phạm Văn Bách", EntityType::Person);

    case.set_person_redaction(PersonRedaction::GivenName);

    assert_eq!(labels(&case), ["B"]);
    assert_eq!(covered_words(&case, &lines_doc(&[&lines])), ["Bách"]);
    assert_eq!(text_layer(&case), "bị cáo Phạm Văn B sinh năm 1990");
}

#[test]
fn people_sharing_an_initial_are_numbered_in_order_of_appearance() {
    let mut case = case(&["Phạm Văn Bách, Trần Thị Bình, Lê Đức và Nguyễn Văn Ân, Hồ Thị An"]);
    for name in ["Phạm Văn Bách", "Trần Thị Bình", "Lê Đức", "Nguyễn Văn Ân", "Hồ Thị An"] {
        add_entity(&mut case, name, EntityType::Person);
    }

    case.set_person_redaction(PersonRedaction::GivenName);

    // Chữ cái bỏ dấu: Đức là D; Ân và An cùng là A nên tính là trùng.
    assert_eq!(labels(&case), ["B1", "B2", "D", "A1", "A2"]);
}

/// Gắn mọi chỗ khớp đúng `text` vào Người có Giá trị gốc `value` (tạo mới nếu chưa có).
fn attach(case: &mut Case, value: &str, text: &str) {
    let hits: Vec<_> = case.search(text, common::EXACT).into_iter().map(|r| r.mention).collect();
    assert!(!hits.is_empty(), "không tìm thấy {text}");
    let existing = case.entities().into_iter().find(|e| e.value == value).map(|e| e.id);
    let target = match existing {
        Some(id) => engine::Target::Existing(id),
        None => engine::Target::New { entity_type: EntityType::Person, value: value.into() },
    };
    case.add_mentions(target, hits).unwrap();
}

#[test]
fn every_mention_keeps_only_the_words_matching_the_family_and_middle_names() {
    let lines = [
        "bị cáo Bách khai",       // chỉ Tên gọi
        "anh Văn Bách nói",       // từ tên đệm
        "ông Phạm Văn Bá ch đến", // OCR tách Tên gọi làm hai mảnh
        "ông Pham Vǎn Bách về",   // OCR đọc lệch họ, tên đệm
        "nhà Phạm Văn ở",         // toàn họ, tên đệm: không thấy Tên gọi, che hết
    ];
    let mut case = case(&lines);
    // Dạng dài trước: chỗ đã gắn thì lần tìm sau bỏ qua.
    for text in ["Phạm Văn Bá ch", "Pham Vǎn Bách", "Văn Bách", "Phạm Văn", "Bách"] {
        attach(&mut case, "Phạm Văn Bách", text);
    }

    case.set_person_redaction(PersonRedaction::GivenName);

    assert_eq!(covered_words(&case, &lines_doc(&[&lines])), ["Bách", "Bách", "Bá", "ch", "Bách", "Phạm", "Văn"]);
    assert_eq!(
        text_layer(&case),
        "bị cáo B khai anh Văn B nói ông Phạm Văn B đến ông Pham Vǎn B về nhà B ở"
    );
}

#[test]
fn a_custom_label_covers_the_whole_name_and_kept_people_take_no_letter() {
    let lines = ["Phạm Văn Bách, Trần Thị Bình, thẩm phán Lê Văn Bảo"];
    let mut case = case(&lines);
    add_entity(&mut case, "Phạm Văn Bách", EntityType::Person);
    let binh = add_entity(&mut case, "Trần Thị Bình", EntityType::Person);
    let bao = add_entity(&mut case, "Lê Văn Bảo", EntityType::Person);
    case.set_custom_label(binh, Some("Bị hại")).unwrap();
    case.set_kept(bao, true).unwrap();

    case.set_person_redaction(PersonRedaction::GivenName);

    // Không ai khác chiếm chữ B: Bách là "B", không phải "B1".
    assert_eq!(labels(&case), ["B", "Bị hại"]);
    assert_eq!(covered_words(&case, &lines_doc(&[&lines])), ["Bách,", "Trần", "Thị", "Bình,"]);
}

#[test]
fn the_redacted_output_shows_the_family_name_yet_leaks_nothing() {
    let engine = common::engine();
    let (pdf, text) = common::text_pdf_with_text(&[&["Bị cáo Phạm Văn Bách", "khai rằng Bách vắng mặt"]]);
    let mut case = Case::new(text);
    add_entity(&mut case, "Phạm Văn Bách", EntityType::Person);
    attach(&mut case, "Phạm Văn Bách", "Bách");
    case.set_person_redaction(PersonRedaction::GivenName);

    let find = leaks_after_export(&engine, &pdf, &case);

    // "Phạm Văn B" không bị nhận là gần giống "Phạm Văn Bách".
    assert_eq!(find(&["Phạm Văn Bách", "Bách"]), []);
    // Họ, tên đệm vẫn đọc được, trên ảnh lẫn lớp chữ.
    assert_eq!(find(&["Phạm Văn"]), [engine::LeakPlace::TextLayer, engine::LeakPlace::Image]);
}

#[test]
fn a_short_given_name_reduced_to_its_letter_is_not_reported_as_a_leak() {
    let engine = common::engine();
    let (pdf, text) =
        common::text_pdf_with_text(&[&["Bị cáo Nguyễn Văn An", "bị hại Trần Thị Ân", "người làm chứng Hồ Thị Hà"]]);
    let mut case = Case::new(text);
    for name in ["Nguyễn Văn An", "Trần Thị Ân", "Hồ Thị Hà"] {
        add_entity(&mut case, name, EntityType::Person);
    }
    case.set_person_redaction(PersonRedaction::GivenName);
    assert_eq!(labels(&case), ["A1", "A2", "H"]);

    let find = leaks_after_export(&engine, &pdf, &case);

    // "Nguyễn Văn A1" hay "Hồ Thị H" chỉ là Nhãn, không phải "Nguyễn Văn An", "Hồ Thị Hà".
    assert_eq!(find(&["Nguyễn Văn An", "Trần Thị Ân", "Hồ Thị Hà"]), []);
}

/// Xuất Bản đã che của `case`, trả về hàm tìm Rò rỉ trên đó: các chỗ (lớp chữ,
/// ảnh) còn thấy mỗi giá trị.
fn leaks_after_export<'a>(
    engine: &'a engine::Engine,
    pdf: &[u8],
    case: &Case,
) -> impl Fn(&[&str]) -> Vec<engine::LeakPlace> + 'a {
    let out = engine.redact(&common::load(engine, pdf), &case.redaction_plan(&[])).unwrap();
    let redacted = common::load(engine, &out);
    move |values: &[&str]| {
        let values: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        let leaks = engine.find_leaks(&redacted, &values, &common::tesseract()).unwrap();
        let mut places: Vec<_> = leaks.into_iter().map(|l| l.place).collect();
        places.sort();
        places
    }
}
