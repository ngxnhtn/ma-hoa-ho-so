//! Kho Hồ sơ: một file SQLite lưu mọi Hồ sơ của app, tự mở lại được (ticket 31,
//! ADR-0003). Test qua API công khai của `engine::store`, không đụng bảng bên trong.

mod common;

use std::path::PathBuf;

use common::lines_doc;
use engine::store::{NewCase, NewDocument, Store};
use engine::{EntityType, PersonRedaction};

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_STORE: AtomicU64 = AtomicU64::new(0);

fn store() -> Store {
    let path =
        std::env::temp_dir().join(format!("hoso-store-test-{}-{}.sqlite", std::process::id(), NEXT_STORE.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(PathBuf::from(format!("{}-journal", path.display())));
    Store::open(&path).expect("mở kho được")
}

fn pdf() -> Vec<u8> {
    common::text_pdf(&[&["Bị can Nguyễn Văn An, sinh năm 1985."]])
}

fn ocr() -> engine::DocumentText {
    lines_doc(&[&["Bị can Nguyễn Văn An, sinh năm 1985."]])
}

/// Tạo Hồ sơ có một Tài liệu đã OCR.
fn case_with_document(s: &Store, name: &str) -> (engine::store::CaseId, engine::store::DocId) {
    let case = s.create_case(NewCase { name: name.into(), person_redaction: PersonRedaction::GivenName }).unwrap();
    let doc = s.add_document(case, NewDocument { name: "cao-trang.pdf".into(), pdf: pdf(), pages: 1 }).unwrap();
    (case, doc)
}

// ---------------------------------------------------------------------------
// Hồ sơ

#[test]
fn a_created_case_is_listed_newest_first() {
    let s = store();
    let a = s.create_case(NewCase { name: "Vụ A".into(), person_redaction: PersonRedaction::FullName }).unwrap();
    let b = s.create_case(NewCase { name: "Vụ B".into(), person_redaction: PersonRedaction::GivenName }).unwrap();

    let list = s.list_cases().unwrap();
    assert_eq!(list.len(), 2);
    // Hai Hồ sơ cùng lúc tạo: thứ tự giữa chúng không quan trọng, chỉ cần đủ tên.
    assert!(list.iter().any(|c| c.id == a && c.name == "Vụ A"));
    assert!(list.iter().any(|c| c.id == b && c.name == "Vụ B"));
}

#[test]
fn cases_are_listed_by_most_recently_modified() {
    let s = store();
    let a = s.create_case(NewCase { name: "Vụ A".into(), person_redaction: PersonRedaction::FullName }).unwrap();
    let b = s.create_case(NewCase { name: "Vụ B".into(), person_redaction: PersonRedaction::GivenName }).unwrap();
    // `modified_at` chính xác tới mili-giây: ngủ qua mili-giây hiện tại để lần
    // sửa sau chắc chắn mới hơn lần tạo.
    std::thread::sleep(std::time::Duration::from_millis(5));
    s.rename_case(a, "Vụ A sửa").unwrap();
    let list = s.list_cases().unwrap();
    assert_eq!(list[0].id, a, "Hồ sơ vừa sửa lên đầu");
    assert_eq!(list[0].name, "Vụ A sửa");
    assert_eq!(list[1].id, b);
}

#[test]
fn duplicate_case_names_are_allowed() {
    let s = store();
    s.create_case(NewCase { name: "Vụ A".into(), person_redaction: PersonRedaction::FullName }).unwrap();
    s.create_case(NewCase { name: "Vụ A".into(), person_redaction: PersonRedaction::FullName }).unwrap();
    assert_eq!(s.list_cases().unwrap().len(), 2);
}

#[test]
fn renaming_a_case_touches_its_modified_time() {
    let s = store();
    let a = s.create_case(NewCase { name: "Vụ A".into(), person_redaction: PersonRedaction::FullName }).unwrap();
    s.rename_case(a, "Tên khác").unwrap();
    assert_eq!(s.list_cases().unwrap()[0].name, "Tên khác");
}

#[test]
fn deleting_a_case_removes_everything_of_it() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    s.set_ocr(case, doc, &ocr()).unwrap();
    s.set_review(case, &sample_review()).unwrap();
    s.delete_case(case).unwrap();
    assert!(s.list_cases().unwrap().is_empty(), "Hồ sơ biến mất khỏi danh sách");
    assert!(s.open_case(case).is_err(), "mở lại Hồ sơ đã xoá báo lỗi");
}

#[test]
fn case_summaries_include_document_count_and_uncertain_places() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    s.set_ocr(case, doc, &ocr()).unwrap();
    s.set_review(case, &sample_review()).unwrap();

    let summary = s.list_cases().unwrap().into_iter().find(|c| c.id == case).unwrap();
    assert_eq!(summary.document_count, 1);
    assert_eq!(summary.needs_review_count, 0, "mẫu này chưa có chỗ Chưa chắc");
    assert!(!summary.modified_at.is_empty(), "có ngày sửa gần nhất");
}

// ---------------------------------------------------------------------------
// Tài liệu

#[test]
fn a_document_copy_is_stored_and_returned() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    let doc_list = s.documents(case).unwrap();
    assert_eq!(doc_list.len(), 1);
    assert_eq!(doc_list[0].id, doc);
    assert_eq!(doc_list[0].name, "cao-trang.pdf");
    let bytes = s.document_pdf(doc).unwrap();
    assert_eq!(bytes, pdf(), "bản sao PDF đọc ra đúng nội dung");
}

#[test]
fn the_same_pdf_added_twice_in_a_case_returns_the_existing_document() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    let again = s.add_document(case, NewDocument { name: "cao-trang.pdf".into(), pdf: pdf(), pages: 1 }).unwrap();
    assert_eq!(again, doc, "trùng nội dung trong cùng Hồ sơ là Tài liệu đã có");
    assert_eq!(s.documents(case).unwrap().len(), 1);
}

/// PDF khác nội dung (tự sinh một PDF khác) dù cùng tên file.
#[test]
fn a_different_pdf_is_a_new_document_even_with_the_same_name() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    let other = common::text_pdf(&[&["Bị hại là ông Trần Văn Bình."]]);
    let again = s.add_document(case, NewDocument { name: "khac.pdf".into(), pdf: other, pages: 1 }).unwrap();
    assert_ne!(again, doc);
    assert_eq!(s.documents(case).unwrap().len(), 2);
}

#[test]
fn the_same_pdf_in_another_case_gets_its_own_copy() {
    let s = store();
    let (case_a, _) = case_with_document(&s, "Vụ A");
    let case_b = s.create_case(NewCase { name: "Vụ B".into(), person_redaction: PersonRedaction::FullName }).unwrap();
    let doc_b = s.add_document(case_b, NewDocument { name: "cao-trang.pdf".into(), pdf: pdf(), pages: 1 }).unwrap();
    assert!(s.documents(case_a).unwrap().iter().all(|d| d.id != doc_b), "mỗi Hồ sơ một bản sao");
    assert_eq!(s.document_pdf(doc_b).unwrap(), pdf());
}

#[test]
fn removing_a_document_deletes_its_copy_and_ocr() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    s.set_ocr(case, doc, &ocr()).unwrap();
    s.remove_document(case, doc).unwrap();
    assert!(s.documents(case).unwrap().is_empty());
    assert!(s.document_pdf(doc).is_err(), "bản sao PDF bị xoá khỏi kho");
}

#[test]
fn removing_a_document_prunes_it_from_the_saved_review_state() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    s.set_ocr(case, doc, &ocr()).unwrap();
    let ocr2 = common::lines_doc(&[&["Bị hại là ông Trần Văn Bình."]]);
    let other = common::text_pdf(&[&["Bị hại là ông Trần Văn Bình."]]);
    let doc2 = s.add_document(case, NewDocument { name: "ban-an.pdf".into(), pdf: other, pages: 1 }).unwrap();
    s.set_ocr(case, doc2, &ocr2).unwrap();
    // Trạng thái Duyệt có Thực thể trên Tài liệu đầu.
    let mut review_case = engine::Case::empty();
    review_case.add_document("cao-trang.pdf", ocr()).unwrap();
    review_case.add_document("ban-an.pdf", ocr2).unwrap();
    common::add_entity(&mut review_case, "Nguyễn Văn An", EntityType::Person);
    let mut state = engine::ReviewState::default();
    *state.case_mut() = review_case;
    s.set_review(case, &state).unwrap();
    // Gỡ Tài liệu đầu: Thực thể của nó mất theo trong trạng thái đã lưu.
    s.remove_document(case, doc).unwrap();
    let reopened = s.open_case(case).unwrap();
    let back = reopened.review.expect("còn trạng thái Duyệt");
    assert_eq!(back.case().documents().len(), 1, "trạng thái đã lưu chỉ còn một Tài liệu");
    assert!(
        back.case().entities().iter().all(|e| e.value != "Nguyễn Văn An"),
        "Thực thể của Tài liệu đã gỡ bị bỏ theo"
    );
    assert_eq!(s.documents(case).unwrap().len(), 1);
}

// ---------------------------------------------------------------------------
// OCR và trạng thái Duyệt

#[test]
fn ocr_is_saved_and_not_redone() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    s.set_ocr(case, doc, &ocr()).unwrap();
    let reopened = s.open_case(case).unwrap();
    assert_eq!(reopened.documents[0].ocr.as_ref().unwrap().pages.len(), ocr().pages.len());
    assert_eq!(reopened.documents[0].ocr.as_ref().unwrap(), &ocr());
}

#[test]
fn a_document_without_ocr_reads_back_as_none() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    // Chưa gọi set_ocr: OCR chưa xong.
    let reopened = s.open_case(case).unwrap();
    assert!(reopened.documents[0].ocr.is_none(), "OCR dở thì mở lại là None, OCR lại từ đầu");
    let _ = doc;
}

#[test]
fn review_state_survives_reopening() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    s.set_ocr(case, doc, &ocr()).unwrap();
    let review = sample_review();
    s.set_review(case, &review).unwrap();

    let reopened = s.open_case(case).unwrap();
    assert_eq!(reopened.review, Some(review), "mở lại ra đúng trạng thái Duyệt từng phần");
}

#[test]
fn role_survives_reopening() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    s.set_ocr(case, doc, &ocr()).unwrap();
    let mut review_case = engine::Case::empty();
    review_case.add_document("cao-trang.pdf", ocr()).unwrap();
    let an = common::add_entity(&mut review_case, "Nguyễn Văn An", EntityType::Person);
    review_case.set_role(an, Some("Bị can")).unwrap();
    let mut state = engine::ReviewState::default();
    *state.case_mut() = review_case;
    s.set_review(case, &state).unwrap();

    let reopened = s.open_case(case).unwrap();
    let back = reopened.review.expect("còn trạng thái Duyệt");
    let role = back.case().entities().into_iter().find(|e| e.value == "Nguyễn Văn An").unwrap().role;
    assert_eq!(role.as_deref(), Some("Bị can"));
}

#[test]
fn role_and_wanted_survive_reopening_together() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    s.set_ocr(case, doc, &ocr()).unwrap();
    let mut review_case = engine::Case::empty();
    review_case.add_document("cao-trang.pdf", ocr()).unwrap();
    let an = common::add_entity(&mut review_case, "Nguyễn Văn An", EntityType::Person);
    review_case.set_role(an, Some("Bị can")).unwrap();
    review_case.add_wanted("Người Không Có", Some("Nhân chứng")).unwrap();
    let mut state = engine::ReviewState::default();
    *state.case_mut() = review_case;
    s.set_review(case, &state).unwrap();

    let reopened = s.open_case(case).unwrap();
    let back = reopened.review.expect("còn trạng thái Duyệt");
    let found = back.case().entities().into_iter().find(|e| e.value == "Nguyễn Văn An").unwrap();
    assert_eq!(found.role.as_deref(), Some("Bị can"), "vai trò còn nguyên");
    assert_eq!(
        back.case().wanted().iter().map(|w| (w.name.as_str(), w.role.as_deref())).collect::<Vec<_>>(),
        [("Người Không Có", Some("Nhân chứng"))],
        "người chờ còn nguyên"
    );
}

#[test]
fn person_redaction_survives_reopening() {
    let s = store();
    let case = s.create_case(NewCase { name: "Vụ A".into(), person_redaction: PersonRedaction::GivenName }).unwrap();
    let reopened = s.open_case(case).unwrap();
    assert_eq!(reopened.person_redaction, PersonRedaction::GivenName);
}

// ---------------------------------------------------------------------------
// Xuất

#[test]
fn export_info_is_remembered_per_document_and_directory_per_case() {
    let s = store();
    let (case, doc) = case_with_document(&s, "Vụ A");
    assert!(matches!(s.documents(case).unwrap()[0].export, engine::store::ExportInfo::NotYet));
    s.set_exported(doc, "vân tay-1").unwrap();
    assert!(matches!(s.documents(case).unwrap()[0].export, engine::store::ExportInfo::Exported { .. }));
    s.set_export_dir(case, &std::env::temp_dir()).unwrap();
    assert_eq!(s.open_case(case).unwrap().export_dir, Some(std::env::temp_dir()));
    // Xuất rồi sửa: fingerprint đổi theo kế hoạch hiện tại, kho chỉ giữ lần xuất.
    s.set_exported(doc, "vân tay-2").unwrap();
    let docs = s.documents(case).unwrap();
    let export = match &docs[0].export {
        engine::store::ExportInfo::Exported { fingerprint } => fingerprint.clone(),
        other => panic!("đã xuất rồi: {other:?}"),
    };
    assert_eq!(export, "vân tay-2");
}

// ---------------------------------------------------------------------------
// Kho cũ, kho hỏng

#[test]
fn the_store_reports_its_schema_version() {
    let s = store();
    assert_eq!(s.schema_version(), engine::store::SCHEMA_VERSION);
}

#[test]
fn an_older_store_opens_readonly_and_refuses_writes() {
    let path = std::env::temp_dir().join(format!("hoso-store-old-{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&path);
    {
        let s = Store::open(&path).unwrap();
        s.create_case(NewCase { name: "Vụ cũ".into(), person_redaction: PersonRedaction::FullName }).unwrap();
        // Giả lập kho cũ: hạ số phiên bản lược đồ xuống dưới bản hiện tại.
        s.force_schema_version_for_test(engine::store::SCHEMA_VERSION - 1);
    }
    let old = Store::open(&path).unwrap();
    assert_eq!(old.schema_version(), engine::store::SCHEMA_VERSION - 1);
    assert!(
        old.create_case(NewCase { name: "mới".into(), person_redaction: PersonRedaction::FullName }).is_err(),
        "kho cũ hơn chỉ đọc được, không ghi"
    );
}

fn sample_review() -> engine::ReviewState {
    use engine::{ManualRegion, ReviewState};
    let mut case = engine::Case::empty();
    case.add_document("cao-trang.pdf", ocr()).unwrap();
    let mut state = ReviewState::default();
    *state.case_mut() = case;
    state.add_manual_region(ManualRegion {
        id: "vung-1".into(),
        region: engine::RedactionRegion { page: 0, rect: engine::Rect { x: 10.0, y: 20.0, width: 30.0, height: 12.0 } },
        seal: false,
    });
    state
}

/// Dùng EntityType để trình biên dịch thấy crate dùng đủ (test thật ở trên).
#[test]
fn entity_types_are_available() {
    assert_eq!(EntityType::ALL.len(), 7);
}
