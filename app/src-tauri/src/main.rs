//! Lớp Tauri mỏng: chỉ chuyển lời gọi từ giao diện sang `engine`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use engine::{
    Case, EntityId, EntityType, Engine, GroundTruth, LabeledRegion, Mention, MentionRef, PageInfo, RedactionPlan,
    RedactionRegion, SearchOptions, SearchResult, Target, Tesseract,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, ipc::Response};

/// Tài liệu đang mở và Hồ sơ của nó (ticket 02: một Tài liệu một lúc).
#[derive(Default)]
struct Session(Mutex<SessionState>);

#[derive(Default)]
struct SessionState {
    /// Đường dẫn Tài liệu đang mở.
    path: Option<PathBuf>,
    pdf: Option<Arc<Vec<u8>>>,
    /// Tăng mỗi lần mở Tài liệu, để bỏ kết quả OCR của Tài liệu cũ.
    generation: u64,
    /// `None` khi OCR chưa xong hoặc thất bại.
    case: Option<Case>,
    /// Huỷ lượt OCR đang chạy khi mở Tài liệu khác.
    cancel_ocr: Arc<AtomicBool>,
}

type CmdResult<T> = Result<T, String>;

/// Lỗi trả về giao diện dưới dạng thông báo.
fn to_message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

const NO_DOCUMENT: &str = "chưa mở Tài liệu";
const NO_CASE: &str = "chưa có văn bản OCR (OCR chưa xong hoặc đã thất bại)";

#[derive(Clone, Serialize)]
struct OcrProgress {
    generation: u64,
    done: usize,
    total: usize,
}

#[derive(Clone, Serialize)]
struct OcrFinished {
    generation: u64,
    /// `None` khi thành công.
    error: Option<String>,
}

#[derive(Serialize)]
struct OpenedDocument {
    generation: u64,
    pages: Vec<PageInfo>,
}

/// Mở Tài liệu và chạy OCR nền; tiến độ báo qua sự kiện `ocr-progress`, kết
/// thúc qua `ocr-finished`. `suggest`: khi OCR xong, biến Đề xuất thuộc các
/// Loại này thành Thực thể; `None` khi đánh dấu Dữ liệu chuẩn, để dữ liệu chuẩn
/// không bắt đầu từ chính kết quả cần đo.
#[tauri::command]
async fn open_document(path: PathBuf, suggest: Option<Vec<EntityType>>, app: AppHandle) -> CmdResult<OpenedDocument> {
    in_background(app, move |app| load_and_start_ocr(path, suggest, app)).await
}

/// Đọc Tài liệu, đặt làm Tài liệu đang mở, và chạy OCR ở một luồng riêng.
fn load_and_start_ocr(path: PathBuf, suggest: Option<Vec<EntityType>>, app: AppHandle) -> CmdResult<OpenedDocument> {
    let session = app.state::<Session>();
    let pdf = Arc::new(std::fs::read(&path).map_err(to_message)?);
    let pages = app.state::<Engine>().pages(&pdf).map_err(to_message)?;
    let cancel = Arc::new(AtomicBool::new(false));
    let generation = {
        let mut s = session.0.lock().unwrap();
        s.cancel_ocr.store(true, Ordering::SeqCst);
        s.cancel_ocr = cancel.clone();
        s.generation += 1;
        s.path = Some(path.clone());
        s.pdf = Some(pdf.clone());
        s.case = None;
        s.generation
    };

    std::thread::spawn(move || {
        let engine = app.state::<Engine>();
        let ocr = app.state::<Tesseract>();
        let progress = |done, total| {
            let _ = app.emit("ocr-progress", OcrProgress { generation, done, total });
        };
        let result = engine.ocr_document(&pdf, ocr.inner(), &progress, &cancel);
        let session = app.state::<Session>();
        let mut s = session.0.lock().unwrap();
        if s.generation != generation {
            return;
        }
        let error = match result {
            Ok(text) => {
                let mut case = Case::new(text);
                if let Some(types) = &suggest {
                    case.suggest_and_propagate(types);
                }
                s.case = Some(case);
                None
            }
            Err(e) => Some(e.to_string()),
        };
        drop(s);
        let _ = app.emit("ocr-finished", OcrFinished { generation, error });
    });

    Ok(OpenedDocument { generation, pages })
}

/// Ảnh JPEG của một trang, dùng để hiển thị (JPEG nén nhanh và nhẹ hơn PNG nhiều).
#[tauri::command]
async fn render_page(index: usize, dpi: f32, app: AppHandle) -> CmdResult<Response> {
    in_background(app, move |app| {
        let pdf = current_pdf(&app)?;
        let img = app.state::<Engine>().render_page(&pdf, index, dpi).map_err(to_message)?;
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, VIEW_JPEG_QUALITY)
            .encode_image(&img)
            .map_err(to_message)?;
        Ok(Response::new(jpeg))
    })
    .await
}

const VIEW_JPEG_QUALITY: u8 = 85;

fn current_pdf(app: &AppHandle) -> CmdResult<Arc<Vec<u8>>> {
    app.state::<Session>().0.lock().unwrap().pdf.clone().ok_or_else(|| NO_DOCUMENT.to_string())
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

/// Sửa Hồ sơ rồi trả về màn Duyệt mới.
fn change(session: &Session, f: impl FnOnce(&mut Case) -> engine::Result<()>) -> CmdResult<CaseView> {
    with_case(session, |c| {
        f(c).map_err(to_message)?;
        Ok(view(c))
    })
}

fn with_case<T>(session: &Session, f: impl FnOnce(&mut Case) -> CmdResult<T>) -> CmdResult<T> {
    let mut s = session.0.lock().unwrap();
    f(s.case.as_mut().ok_or(NO_CASE)?)
}

#[tauri::command]
fn case_view(session: State<Session>) -> CmdResult<CaseView> {
    with_case(&session, |c| Ok(view(c)))
}

/// Bấm Đề xuất: thêm Đề xuất thuộc các Loại `types` thành Thực thể rồi Lan
/// truyền, giữ nguyên Thực thể đã có (bấm lại sau khi bật thêm Loại trong Cài
/// đặt). Chạy nền vì Lan truyền tìm khắp Tài liệu.
#[tauri::command]
async fn suggest(types: Vec<EntityType>, app: AppHandle) -> CmdResult<CaseView> {
    in_background(app, move |app| {
        change(&app.state::<Session>(), |c| {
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
fn page_words(page: usize, session: State<Session>) -> CmdResult<Vec<WordView>> {
    with_case(&session, |c| {
        let words = c.text().pages.get(page).map_or(&[][..], |p| &p.words[..]);
        Ok(words.iter().enumerate().map(|(index, w)| WordView { index, text: w.text.clone(), bbox: w.bbox }).collect())
    })
}

#[tauri::command]
fn search(query: String, options: SearchOptions, session: State<Session>) -> CmdResult<Vec<SearchResult>> {
    with_case(&session, |c| Ok(c.search(&query, options)))
}

#[tauri::command]
/// `declined`: các kết quả tìm kiếm người dùng đã bỏ chọn, để Lan truyền không gắn vào đó.
fn add_mentions(
    target: Target,
    mentions: Vec<Mention>,
    details: Option<NewEntityDetails>,
    declined: Option<Vec<Mention>>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    with_case(&session, |c| {
        c.decline(declined.unwrap_or_default());
        attach(c, target, details, |c, t| c.add_mentions(t, mentions))
    })
}

/// Gắn một Vùng che vẽ tay vào Thực thể.
#[tauri::command]
fn add_region(
    target: Target,
    region: RedactionRegion,
    details: Option<NewEntityDetails>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    with_case(&session, |c| attach(c, target, details, |c, t| c.add_region(t, region)))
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
fn merge_entities(from: EntityId, into: EntityId, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, |c| c.merge(from, into))
}

/// Tách các Lần nhắc ở vị trí `indices` của Thực thể `id` thành Thực thể mới.
#[tauri::command]
fn split_entity(id: EntityId, indices: Vec<usize>, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, |c| c.split(id, &indices).map(|_| ()))
}

/// Sửa Loại, Tên loại (Loại Khác) và Nhãn tuỳ chỉnh của Thực thể cùng lúc.
#[tauri::command]
fn edit_entity(
    id: EntityId,
    entity_type: EntityType,
    category: Option<String>,
    custom_label: Option<String>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    change(&session, |c| c.edit_entity(id, entity_type, category.as_deref(), custom_label.as_deref()))
}

/// Xác nhận một Lần nhắc Cần duyệt đúng là của Thực thể đó.
#[tauri::command]
fn mark_reviewed(at: MentionRef, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, |c| c.mark_reviewed(at))
}

#[tauri::command]
fn remove_mention(at: MentionRef, session: State<Session>) -> CmdResult<CaseView> {
    with_case(&session, |c| {
        c.remove_mention(at).map_err(to_message)?;
        Ok(view(c))
    })
}

#[tauri::command]
fn default_ground_truth_path(input: PathBuf) -> PathBuf {
    engine::ground_truth_path(&input)
}

fn document_name(path: &std::path::Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Lưu các Thực thể của Hồ sơ thành dữ liệu chuẩn của Tài liệu đang mở.
#[tauri::command]
fn save_ground_truth(output: PathBuf, session: State<Session>) -> CmdResult<()> {
    let s = session.0.lock().unwrap();
    let path = s.path.as_ref().ok_or(NO_DOCUMENT)?;
    let case = s.case.as_ref().ok_or(NO_CASE)?;
    let json = serde_json::to_vec_pretty(&case.ground_truth(&document_name(path))).map_err(to_message)?;
    std::fs::write(output, json).map_err(to_message)
}

/// Mở dữ liệu chuẩn của Tài liệu đang mở để sửa tiếp (thay các Thực thể hiện có).
#[tauri::command]
fn open_ground_truth(input: PathBuf, session: State<Session>) -> CmdResult<CaseView> {
    let truth = GroundTruth::from_json(&std::fs::read(&input).map_err(to_message)?).map_err(to_message)?;
    let mut s = session.0.lock().unwrap();
    let current = document_name(s.path.as_ref().ok_or(NO_DOCUMENT)?);
    if truth.document != current {
        return Err(format!("đây là dữ liệu chuẩn của {}, không phải của {current}", truth.document));
    }
    let case = s.case.as_ref().ok_or(NO_CASE)?;
    let reopened = Case::from_ground_truth(case.text().clone(), &truth);
    let v = view(&reopened);
    s.case = Some(reopened);
    Ok(v)
}

/// Bật/tắt Giữ lại: Thực thể Giữ lại không bị che và không chiếm số Nhãn.
#[tauri::command]
fn set_kept(id: EntityId, kept: bool, session: State<Session>) -> CmdResult<CaseView> {
    with_case(&session, |c| {
        c.set_kept(id, kept).map_err(to_message)?;
        Ok(view(c))
    })
}

#[tauri::command]
fn remove_entity(id: EntityId, session: State<Session>) -> CmdResult<CaseView> {
    with_case(&session, |c| {
        c.remove_entity(id);
        Ok(view(c))
    })
}

#[tauri::command]
fn default_output_path(input: PathBuf) -> PathBuf {
    engine::redacted_output_path(&input)
}

/// Xuất Bản đã che: Vùng che vẽ tay cộng các Thực thể. Nếu OCR thất bại thì
/// chỉ có Vùng che vẽ tay và không có lớp chữ.
#[tauri::command]
async fn export_redacted(regions: Vec<RedactionRegion>, output: PathBuf, app: AppHandle) -> CmdResult<()> {
    in_background(app, move |app| write_redacted_output(regions, output, app)).await
}

#[derive(Clone, Serialize)]
struct ExportProgress {
    done: usize,
    total: usize,
}

fn write_redacted_output(regions: Vec<RedactionRegion>, output: PathBuf, app: AppHandle) -> CmdResult<()> {
    let (pdf, plan) = {
        let session = app.state::<Session>();
        let s = session.0.lock().unwrap();
        let pdf = s.pdf.clone().ok_or(NO_DOCUMENT)?;
        let plan = match &s.case {
            Some(case) => case.redaction_plan(&regions),
            None => RedactionPlan::from_regions(&regions),
        };
        (pdf, plan)
    };
    let progress = |done, total| {
        let _ = app.emit("export-progress", ExportProgress { done, total });
    };
    let out = app.state::<Engine>().redact_with_progress(&pdf, &plan, &progress).map_err(to_message)?;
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
            export_redacted
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
