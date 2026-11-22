//! Lớp Tauri mỏng: chỉ chuyển lời gọi từ giao diện sang `engine`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

mod queue;

use queue::OcrQueue;

use engine::{
    Case, Document, EntityId, EntityType, Engine, GroundTruth, LabeledRegion, Mention, MentionRef, PageInfo, RedactionPlan,
    RedactionRegion, SearchOptions, SearchResult, Target, Tesseract,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, ipc::Response};

/// Các Tài liệu đang mở, mỗi Tài liệu một tab, độc lập với nhau.
#[derive(Default)]
struct Session(Mutex<SessionState>);

#[derive(Default)]
struct SessionState {
    next_id: u64,
    open: HashMap<DocId, OpenDocument>,
    queue: OcrQueue<DocId>,
}

/// Chỉ tới một Tài liệu đang mở (một tab). Không dùng lại sau khi đóng tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
struct DocId(u64);

/// Một Tài liệu đang mở và Hồ sơ của nó.
struct OpenDocument {
    path: PathBuf,
    document: Arc<Document>,
    /// `None` khi OCR chưa xong hoặc thất bại.
    case: Option<Case>,
    /// Các Loại cần Đề xuất khi OCR xong; `None`: không Đề xuất.
    suggest: Option<Vec<EntityType>>,
    /// Đặt khi đóng tab, để dừng lượt OCR của Tài liệu này.
    cancel: Arc<AtomicBool>,
}

type CmdResult<T> = Result<T, String>;

/// Lỗi trả về giao diện dưới dạng thông báo.
fn to_message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

const NO_DOCUMENT: &str = "Tài liệu đã đóng";
const NO_CASE: &str = "chưa có văn bản OCR (OCR chưa xong hoặc đã thất bại)";

#[derive(Clone, Serialize)]
struct OcrProgress {
    doc: DocId,
    done: usize,
    total: usize,
}

#[derive(Clone, Serialize)]
struct OcrFinished {
    doc: DocId,
    /// `None` khi thành công.
    error: Option<String>,
}

#[derive(Serialize)]
struct OpenedDocument {
    doc: DocId,
    pages: Vec<PageInfo>,
}

/// Mở Tài liệu trong một tab mới và xếp nó vào hàng đợi OCR. Tiến độ báo qua
/// sự kiện `ocr-progress`, kết thúc qua `ocr-finished`, hàng đợi qua
/// `ocr-queue`. `suggest`: khi OCR xong, biến Đề xuất thuộc các Loại này thành
/// Thực thể; `None` khi đánh dấu Dữ liệu chuẩn, để dữ liệu chuẩn không bắt đầu
/// từ chính kết quả cần đo.
#[tauri::command]
async fn open_document(path: PathBuf, suggest: Option<Vec<EntityType>>, app: AppHandle) -> CmdResult<OpenedDocument> {
    in_background(app, move |app| {
        let bytes = std::fs::read(&path).map_err(to_message)?;
        let document = Arc::new(app.state::<Engine>().load(bytes).map_err(to_message)?);
        let pages = document.pages().to_vec();
        let session = app.state::<Session>();
        let mut s = session.0.lock().unwrap();
        s.next_id += 1;
        let doc = DocId(s.next_id);
        let cancel = Arc::new(AtomicBool::new(false));
        s.open.insert(doc, OpenDocument { path, document, case: None, suggest, cancel });
        let start = s.queue.push(doc);
        emit_queue(&app, &s);
        drop(s);
        if let Some(next) = start {
            start_ocr(app.clone(), next);
        }
        Ok(OpenedDocument { doc, pages })
    })
    .await
}

/// Đóng tab: bỏ Tài liệu, huỷ lượt OCR của nó (đang chạy hoặc đang chờ).
#[tauri::command]
fn close_document(doc: DocId, app: AppHandle) {
    let session = app.state::<Session>();
    let mut s = session.0.lock().unwrap();
    if let Some(open) = s.open.remove(&doc) {
        open.cancel.store(true, Ordering::SeqCst);
    }
    let start = s.queue.remove(doc);
    emit_queue(&app, &s);
    drop(s);
    if let Some(next) = start {
        start_ocr(app.clone(), next);
    }
}

fn emit_queue(app: &AppHandle, s: &SessionState) {
    let _ = app.emit("ocr-queue", s.queue.view());
}

/// OCR Tài liệu `doc` ở một luồng riêng; xong (hoặc lỗi) thì Tài liệu kế tiếp
/// trong hàng đợi chạy.
fn start_ocr(app: AppHandle, doc: DocId) {
    std::thread::spawn(move || {
        let job = {
            let s = app.state::<Session>();
            let s = s.0.lock().unwrap();
            s.open.get(&doc).map(|o| (o.document.clone(), o.suggest.clone(), o.cancel.clone()))
        };
        let error = match job {
            Some((document, suggest, cancel)) => {
                let engine = app.state::<Engine>();
                let ocr = app.state::<Tesseract>();
                let progress = |done, total| {
                    let _ = app.emit("ocr-progress", OcrProgress { doc, done, total });
                };
                // Đề xuất ngoài khoá, để các tab khác không phải chờ.
                engine.ocr_document(&document, ocr.inner(), &progress, &cancel).map(|text| {
                    let mut case = Case::new(text);
                    if let Some(types) = &suggest {
                        case.suggest_and_propagate(types);
                    }
                    case
                })
            }
            None => Err(engine::Error::Cancelled),
        };
        let session = app.state::<Session>();
        let mut s = session.0.lock().unwrap();
        // Tab đã đóng trong lúc OCR: bỏ kết quả.
        if let Some(open) = s.open.get_mut(&doc) {
            let error = match error {
                Ok(case) => {
                    open.case = Some(case);
                    None
                }
                Err(e) => Some(e.to_string()),
            };
            let _ = app.emit("ocr-finished", OcrFinished { doc, error });
        }
        let next = s.queue.finish(doc);
        emit_queue(&app, &s);
        drop(s);
        if let Some(next) = next {
            start_ocr(app.clone(), next);
        }
    });
}

/// Ảnh JPEG của một trang, dùng để hiển thị (JPEG nén nhanh và nhẹ hơn PNG nhiều).
#[tauri::command]
async fn render_page(doc: DocId, index: usize, dpi: f32, app: AppHandle) -> CmdResult<Response> {
    in_background(app, move |app| {
        let document = document(&app, doc)?;
        let img = app.state::<Engine>().render_page(&document, index, dpi).map_err(to_message)?;
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, VIEW_JPEG_QUALITY)
            .encode_image(&img)
            .map_err(to_message)?;
        Ok(Response::new(jpeg))
    })
    .await
}

const VIEW_JPEG_QUALITY: u8 = 85;

fn document(app: &AppHandle, doc: DocId) -> CmdResult<Arc<Document>> {
    let s = app.state::<Session>();
    let s = s.0.lock().unwrap();
    s.open.get(&doc).map(|o| o.document.clone()).ok_or_else(|| NO_DOCUMENT.to_string())
}

/// Chạy việc nặng (dựng trang, OCR, xuất) ngoài luồng chính của cửa sổ, để
/// giao diện không bị đứng.
async fn in_background<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(AppHandle) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    tauri::async_runtime::spawn_blocking(move || work(app)).await.map_err(to_message)?
}

#[derive(Serialize)]
struct EntityTypeView {
    id: EntityType,
    name: &'static str,
}

#[tauri::command]
fn entity_types() -> Vec<EntityTypeView> {
    EntityType::ALL.iter().map(|&t| EntityTypeView { id: t, name: t.label_prefix() }).collect()
}

#[derive(Serialize)]
struct EntityView {
    id: EntityId,
    entity_type: EntityType,
    kept: bool,
    suggested: bool,
    /// `None` khi Giữ lại.
    label: Option<String>,
    category: Option<String>,
    custom_label: Option<String>,
    value: String,
    mention_count: usize,
    first_page: usize,
    /// Theo thứ tự đọc, để Duyệt từng Lần nhắc.
    mentions: Vec<MentionView>,
    /// Số Lần nhắc Cần duyệt.
    needs_review: usize,
}

#[derive(Serialize)]
struct MentionView {
    text: String,
    page: usize,
    needs_review: bool,
}

/// Những gì màn Duyệt cần: danh sách Thực thể, các Vùng che có Nhãn để vẽ, và
/// vị trí các Lần nhắc của Thực thể Giữ lại (không che, chỉ đánh dấu khi Duyệt).
#[derive(Serialize)]
struct CaseView {
    entities: Vec<EntityView>,
    regions: Vec<LabeledRegion>,
    kept_regions: Vec<LabeledRegion>,
}

fn view(case: &Case) -> CaseView {
    let entities = case
        .entities()
        .into_iter()
        .map(|e| EntityView {
            kept: e.kept,
            suggested: e.suggested,
            category: e.category,
            custom_label: e.custom_label,
            first_page: e.mentions.first().map_or(0, Mention::first_page),
            mention_count: e.mentions.len(),
            needs_review: e.needs_review.iter().filter(|r| **r).count(),
            mentions: e
                .mentions
                .iter()
                .zip(&e.needs_review)
                .map(|(m, &needs_review)| MentionView { text: m.text.clone(), page: m.first_page(), needs_review })
                .collect(),
            id: e.id,
            entity_type: e.entity_type,
            label: e.label,
            value: e.value,
        })
        .collect();
    CaseView { entities, regions: case.redaction_plan(&[]).regions, kept_regions: case.kept_regions() }
}

/// Sửa Hồ sơ của Tài liệu `doc` rồi trả về màn Duyệt mới.
fn change(session: &Session, doc: DocId, f: impl FnOnce(&mut Case) -> engine::Result<()>) -> CmdResult<CaseView> {
    with_case(session, doc, |c| {
        f(c).map_err(to_message)?;
        Ok(view(c))
    })
}

fn with_case<T>(session: &Session, doc: DocId, f: impl FnOnce(&mut Case) -> CmdResult<T>) -> CmdResult<T> {
    let mut s = session.0.lock().unwrap();
    let open = s.open.get_mut(&doc).ok_or(NO_DOCUMENT)?;
    f(open.case.as_mut().ok_or(NO_CASE)?)
}

#[tauri::command]
fn case_view(doc: DocId, session: State<Session>) -> CmdResult<CaseView> {
    with_case(&session, doc, |c| Ok(view(c)))
}

/// Bấm Đề xuất: thêm Đề xuất thuộc các Loại `types` thành Thực thể rồi Lan
/// truyền, giữ nguyên Thực thể đã có (bấm lại sau khi bật thêm Loại trong Cài
/// đặt). Chạy nền vì Lan truyền tìm khắp Tài liệu.
#[tauri::command]
async fn suggest(doc: DocId, types: Vec<EntityType>, app: AppHandle) -> CmdResult<CaseView> {
    in_background(app, move |app| {
        change(&app.state::<Session>(), doc, |c| {
            c.suggest_and_propagate(&types);
            Ok(())
        })
    })
    .await
}

/// Một từ OCR trên trang, để dựng lớp chữ bôi đen được.
#[derive(Serialize)]
struct WordView {
    index: usize,
    text: String,
    bbox: engine::Rect,
}

#[tauri::command]
fn page_words(doc: DocId, page: usize, session: State<Session>) -> CmdResult<Vec<WordView>> {
    with_case(&session, doc, |c| {
        let words = c.text().pages.get(page).map_or(&[][..], |p| &p.words[..]);
        Ok(words.iter().enumerate().map(|(index, w)| WordView { index, text: w.text.clone(), bbox: w.bbox }).collect())
    })
}

#[tauri::command]
fn search(doc: DocId, query: String, options: SearchOptions, session: State<Session>) -> CmdResult<Vec<SearchResult>> {
    with_case(&session, doc, |c| Ok(c.search(&query, options)))
}

#[tauri::command]
/// `declined`: các kết quả tìm kiếm người dùng đã bỏ chọn, để Lan truyền không gắn vào đó.
fn add_mentions(
    doc: DocId,
    target: Target,
    mentions: Vec<Mention>,
    details: Option<NewEntityDetails>,
    declined: Option<Vec<Mention>>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    with_case(&session, doc, |c| {
        c.decline(declined.unwrap_or_default());
        attach(c, target, details, |c, t| c.add_mentions(t, mentions))
    })
}

/// Gắn một Vùng che vẽ tay vào Thực thể.
#[tauri::command]
fn add_region(
    doc: DocId,
    target: Target,
    region: RedactionRegion,
    details: Option<NewEntityDetails>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    with_case(&session, doc, |c| attach(c, target, details, |c, t| c.add_region(t, region)))
}

/// Chi tiết cho Thực thể mới: tên loại (Loại Khác) và Nhãn tuỳ chỉnh.
#[derive(serde::Deserialize, Default)]
struct NewEntityDetails {
    category: Option<String>,
    custom_label: Option<String>,
}

/// Gắn vào Thực thể; với Thực thể mới thì kiểm tra Nhãn tuỳ chỉnh trước khi tạo
/// (không tạo rồi mới xoá), rồi đặt tên loại và Nhãn.
fn attach(
    c: &mut Case,
    target: Target,
    details: Option<NewEntityDetails>,
    add: impl FnOnce(&mut Case, Target) -> engine::Result<EntityId>,
) -> CmdResult<CaseView> {
    let new_entity = matches!(target, Target::New { .. });
    let details = details.filter(|_| new_entity).unwrap_or_default();
    let custom = details.custom_label.as_deref().map(str::trim).filter(|l| !l.is_empty());
    if let Some(label) = custom {
        c.check_label_free(None, label).map_err(to_message)?;
    }
    let id = add(c, target).map_err(to_message)?;
    if let Some(category) = &details.category {
        c.set_category(id, category).map_err(to_message)?;
    }
    c.set_custom_label(id, custom).map_err(to_message)?;
    // Thực thể mới: tìm luôn các Lần nhắc khác của nó (và tên gọi, với Người),
    // trừ khi đang đánh dấu tay.
    if new_entity {
        c.propagate_if_suggested();
    }
    Ok(view(c))
}

/// Gộp Thực thể `from` vào `into`.
#[tauri::command]
fn merge_entities(doc: DocId, from: EntityId, into: EntityId, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |c| c.merge(from, into))
}

/// Tách các Lần nhắc ở vị trí `indices` của Thực thể `id` thành Thực thể mới.
#[tauri::command]
fn split_entity(doc: DocId, id: EntityId, indices: Vec<usize>, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |c| c.split(id, &indices).map(|_| ()))
}

/// Sửa Loại, Tên loại (Loại Khác) và Nhãn tuỳ chỉnh của Thực thể cùng lúc.
#[tauri::command]
fn edit_entity(
    doc: DocId,
    id: EntityId,
    entity_type: EntityType,
    category: Option<String>,
    custom_label: Option<String>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    change(&session, doc, |c| c.edit_entity(id, entity_type, category.as_deref(), custom_label.as_deref()))
}

/// Xác nhận một Lần nhắc Cần duyệt đúng là của Thực thể đó.
#[tauri::command]
fn mark_reviewed(doc: DocId, at: MentionRef, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |c| c.mark_reviewed(at))
}

#[tauri::command]
fn remove_mention(doc: DocId, at: MentionRef, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |c| c.remove_mention(at))
}

#[tauri::command]
fn default_ground_truth_path(input: PathBuf) -> PathBuf {
    engine::ground_truth_path(&input)
}

fn document_name(path: &std::path::Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Lưu các Thực thể của Hồ sơ thành dữ liệu chuẩn của Tài liệu `doc`.
#[tauri::command]
fn save_ground_truth(doc: DocId, output: PathBuf, session: State<Session>) -> CmdResult<()> {
    let s = session.0.lock().unwrap();
    let open = s.open.get(&doc).ok_or(NO_DOCUMENT)?;
    let case = open.case.as_ref().ok_or(NO_CASE)?;
    let json = serde_json::to_vec_pretty(&case.ground_truth(&document_name(&open.path))).map_err(to_message)?;
    std::fs::write(output, json).map_err(to_message)
}

/// Mở dữ liệu chuẩn của Tài liệu `doc` để sửa tiếp (thay các Thực thể hiện có).
#[tauri::command]
fn open_ground_truth(doc: DocId, input: PathBuf, session: State<Session>) -> CmdResult<CaseView> {
    let truth = GroundTruth::from_json(&std::fs::read(&input).map_err(to_message)?).map_err(to_message)?;
    let mut s = session.0.lock().unwrap();
    let open = s.open.get_mut(&doc).ok_or(NO_DOCUMENT)?;
    let current = document_name(&open.path);
    if truth.document != current {
        return Err(format!("đây là dữ liệu chuẩn của {}, không phải của {current}", truth.document));
    }
    let case = open.case.as_ref().ok_or(NO_CASE)?;
    let reopened = Case::from_ground_truth(case.text().clone(), &truth);
    let v = view(&reopened);
    open.case = Some(reopened);
    Ok(v)
}

/// Bật/tắt Giữ lại: Thực thể Giữ lại không bị che và không chiếm số Nhãn.
#[tauri::command]
fn set_kept(doc: DocId, id: EntityId, kept: bool, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |c| c.set_kept(id, kept))
}

#[tauri::command]
fn remove_entity(doc: DocId, id: EntityId, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |c| {
        c.remove_entity(id);
        Ok(())
    })
}

#[tauri::command]
fn default_output_path(input: PathBuf) -> PathBuf {
    engine::redacted_output_path(&input)
}

/// Bản đã che của `input` khi "Xuất tất cả" vào thư mục `dir`.
#[derive(Serialize)]
struct ExportTarget {
    path: PathBuf,
    /// Đã có file trùng tên: hỏi trước khi ghi đè.
    exists: bool,
}

#[tauri::command]
fn export_target(dir: PathBuf, input: PathBuf) -> ExportTarget {
    let name = engine::redacted_output_path(&input).file_name().map(PathBuf::from).unwrap_or_default();
    let path = dir.join(name);
    ExportTarget { exists: path.exists(), path }
}

/// Xuất Bản đã che: Vùng che vẽ tay cộng các Thực thể. Nếu OCR thất bại thì
/// chỉ có Vùng che vẽ tay và không có lớp chữ.
#[tauri::command]
async fn export_redacted(doc: DocId, regions: Vec<RedactionRegion>, output: PathBuf, app: AppHandle) -> CmdResult<()> {
    in_background(app, move |app| write_redacted_output(doc, regions, output, app)).await
}

#[derive(Clone, Serialize)]
struct ExportProgress {
    doc: DocId,
    done: usize,
    total: usize,
}

fn write_redacted_output(doc: DocId, regions: Vec<RedactionRegion>, output: PathBuf, app: AppHandle) -> CmdResult<()> {
    let (document, plan) = {
        let session = app.state::<Session>();
        let s = session.0.lock().unwrap();
        let open = s.open.get(&doc).ok_or(NO_DOCUMENT)?;
        let plan = match &open.case {
            Some(case) => case.redaction_plan(&regions),
            None => RedactionPlan::from_regions(&regions),
        };
        (open.document.clone(), plan)
    };
    let progress = |done, total| {
        let _ = app.emit("export-progress", ExportProgress { doc, done, total });
    };
    let out = app.state::<Engine>().redact_with_progress(&document, &plan, &progress).map_err(to_message)?;
    std::fs::write(output, out).map_err(to_message)
}

/// Thứ tự tìm: biến môi trường, `vendor/` khi dev, thư mục resource khi đóng gói.
fn vendored(app: &tauri::App, env: &str, dev: &str, bundled: &str) -> PathBuf {
    if let Ok(dir) = std::env::var(env) {
        return dir.into();
    }
    if cfg!(debug_assertions) {
        return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vendor").join(dev);
    }
    app.path().resource_dir().unwrap_or_default().join(bundled)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            app.manage(Engine::new(&vendored(app, "PDFIUM_LIB_DIR", "pdfium/lib", ""))?);
            let program = std::env::var("TESSERACT_PATH").unwrap_or_else(|_| "tesseract".into());
            app.manage(Tesseract::new(program.into(), vendored(app, "TESSDATA_DIR", "tessdata", "tessdata")));
            app.manage(Session::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_document,
            close_document,
            render_page,
            entity_types,
            case_view,
            suggest,
            search,
            page_words,
            add_mentions,
            add_region,
            remove_mention,
            remove_entity,
            set_kept,
            merge_entities,
            split_entity,
            edit_entity,
            mark_reviewed,
            default_ground_truth_path,
            save_ground_truth,
            open_ground_truth,
            default_output_path,
            export_target,
            export_redacted
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
