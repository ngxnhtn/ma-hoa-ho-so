//! Lớp Tauri mỏng: chỉ chuyển lời gọi từ giao diện sang `engine`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

mod pdf_picker;
mod queue;

use queue::OcrQueue;

use engine::{
    AppleVision, Bundled, Case, Document, EntityId, EntityMatch, EntityType, Engine, ExportOptions, GroundTruth, LabeledRegion, ManualRegion,
    Mention, MentionRef,
    OcrEngine, PageInfo, PersonRedaction, QueryKind, RedactionColor, Review, ReviewState, SearchOptions, SearchResult, TableFormat,
    Target, Tesseract,
};
use engine::store::{CaseId as StoredCaseId, CaseSummary, DocId as StoredDocId, NewCase, NewDocument, Store};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, ipc::Response};

/// Các Tài liệu đang mở, mỗi Tài liệu một tab, độc lập với nhau. Khoá này chỉ
/// giữ trong chốc lát (tra tab, đổi hàng đợi); việc trên Hồ sơ của một tab dùng
/// khoá riêng của tab đó, để tab này Đề xuất không làm tab khác phải chờ.
/// Kho (`Store`) nằm ngoài khoá chung: mọi thao tác lấy khoá chung trước, kho
/// sau, theo đúng thứ tự này.
struct Session(Mutex<SessionState>, Store);

impl Session {
    fn with_store(store: Store) -> Self {
        Self(Mutex::new(SessionState::default()), store)
    }
}

#[derive(Default)]
struct SessionState {
    next_id: u64,
    tabs: HashMap<TabId, Arc<Tab>>,
    queue: OcrQueue<TabId>,
}

impl SessionState {
    fn tab(&self, doc: TabId) -> CmdResult<Arc<Tab>> {
        self.tabs.get(&doc).cloned().ok_or_else(|| NO_DOCUMENT.to_string())
    }
}

/// Chỉ tới một tab đang mở (một Tài liệu của một Hồ sơ). Không dùng lại sau khi đóng tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
struct TabId(u64);

/// Một tab: Tài liệu đang mở và việc Duyệt nó. Các tab của cùng một Hồ sơ dùng
/// chung một `Review` (Thực thể, Lần nhắc, Vùng che của cả Hồ sơ).
struct Tab {
    /// Đường dẫn thật (đã giải symlink), để nhận ra Tài liệu đã có tab.
    path: PathBuf,
    document: Document,
    /// Hồ sơ dùng chung của tab (nhiều Tài liệu, giữ chỗ từ lúc mở, có chữ khi
    /// OCR xong), Vùng che vẽ tay và lịch sử Hoàn tác chung của Hồ sơ.
    review: Arc<Mutex<Review>>,
    /// Tài liệu của tab trong Hồ sơ dùng chung đó.
    case_doc: engine::DocumentId,
    /// Hồ sơ và Tài liệu tương ứng trong kho (ticket 31): tự lưu sau mỗi thay đổi.
    case_id: StoredCaseId,
    store_doc: StoredDocId,
    /// Engine OCR chọn trong Cài đặt lúc mở.
    ocr_engine: OcrChoice,
    /// Đặt khi đóng tab, để dừng lượt OCR của Tài liệu này.
    cancel: AtomicBool,
}

type CmdResult<T> = Result<T, String>;

/// Lỗi trả về giao diện dưới dạng thông báo.
fn to_message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

const NO_DOCUMENT: &str = "Tài liệu đã đóng";

#[derive(Clone, Serialize)]
struct OcrProgress {
    doc: TabId,
    done: usize,
    total: usize,
}

#[derive(Clone, Serialize)]
struct OcrFinished {
    doc: TabId,
    /// `None` khi thành công.
    error: Option<String>,
}

/// Trả lời `open_documents` / `open_case`: các tab vừa mở của một Hồ sơ.
#[derive(Serialize)]
struct OpenedCase {
    case: StoredCaseId,
    name: String,
    tabs: Vec<OpenedTab>,
    /// Hồ sơ đã có tab từ trước: không mở thêm.
    already_open: bool,
}

/// Một tab vừa mở (hay đã có) của Hồ sơ.
#[derive(Serialize)]
struct OpenedTab {
    doc: TabId,
    /// Tài liệu của tab trong Hồ sơ dùng chung: để biết tab đang xem Tài liệu nào.
    engine_doc: engine::DocumentId,
    /// Tên Tài liệu hiển thị (tên file, không kèm đường dẫn).
    name: String,
    pages: Vec<PageInfo>,
    /// Tài liệu chưa OCR xong: đã xếp vào hàng đợi, xong báo qua `ocr-finished`.
    needs_ocr: bool,
    already_open: bool,
}

/// Lưu trạng thái Duyệt của tab vào kho (tự lưu sau mỗi thay đổi, kể cả Hoàn
/// tác, Làm lại). Lỗi kho làm lệnh gọi thất bại ngay: im lặng mà tưởng đã lưu
/// thì mất công Duyệt.
fn persist(session: &Session, doc: TabId) -> engine::Result<()> {
    let tab = tab(session, doc).map_err(engine::Error::Store)?;
    let review = tab.review.lock().unwrap();
    session.1.set_review(tab.case_id, review.state())
}

/// Hộp chọn Tài liệu PDF để mở (chọn được nhiều); `None` khi huỷ.
#[tauri::command]
async fn pick_pdfs(window: tauri::WebviewWindow, app: AppHandle) -> CmdResult<Option<Vec<PathBuf>>> {
    pdf_picker::pick(window, app).await
}

/// Đóng tab: bỏ Tài liệu khỏi RAM, huỷ lượt OCR của nó (đang chạy hoặc đang
/// chờ). Hồ sơ đã tự lưu trong kho sau mỗi thay đổi nên đóng là mở lại được.
#[tauri::command]
fn close_document(doc: TabId, app: AppHandle) {
    let session = app.state::<Session>();
    let mut s = session.0.lock().unwrap();
    if let Some(tab) = s.tabs.remove(&doc) {
        tab.cancel.store(true, Ordering::SeqCst);
    }
    s.queue.remove(doc);
    queue_changed(&app, s, None);
}

/// Hàng đợi vừa đổi: báo giao diện, nhả khoá, rồi chạy Tài liệu kế tiếp (nếu có).
fn queue_changed(app: &AppHandle, s: MutexGuard<SessionState>, next: Option<TabId>) {
    let _ = app.emit("ocr-queue", s.queue.view());
    drop(s);
    if let Some(next) = next {
        start_ocr(app.clone(), next);
    }
}

/// OCR Tài liệu `doc` ở một luồng riêng; xong (hoặc lỗi, hoặc bị huỷ) thì Tài
/// liệu kế tiếp trong hàng đợi chạy.
fn start_ocr(app: AppHandle, doc: TabId) {
    std::thread::spawn(move || {
        let session = app.state::<Session>();
        let tab = session.0.lock().unwrap().tab(doc).ok();
        if let Some(tab) = tab {
            let engine = app.state::<Engine>();
            let progress = |done, total| {
                let _ = app.emit("ocr-progress", OcrProgress { doc, done, total });
            };
            let ocr = app.state::<OcrEngines>().inner().get(tab.ocr_engine);
            let text = ocr.and_then(|ocr| engine.ocr_document(&tab.document, ocr, &progress, &tab.cancel));
            // Tab đã đóng trong lúc OCR: bỏ kết quả.
            if !tab.cancel.load(Ordering::SeqCst) {
                let done = text.and_then(|text| tab.review.lock().unwrap().set_document_text(tab.case_doc, text));
                let error = match done {
                    Ok(()) => persist_ocr(&session, &tab).err().map(|e| e.to_string()),
                    Err(e) => Some(e.to_string()),
                };
                let _ = app.emit("ocr-finished", OcrFinished { doc, error });
            }
        }
        let mut s = session.0.lock().unwrap();
        let next = s.queue.finish(doc);
        queue_changed(&app, s, next);
    });
}

/// OCR xong: lưu kết quả OCR của Tài liệu rồi lưu trạng thái Duyệt, để mở lại
/// không OCR lại.
fn persist_ocr(session: &Session, tab: &Tab) -> engine::Result<()> {
    let review = tab.review.lock().unwrap();
    if let Ok(text) = review.state().case().document_text(tab.case_doc) {
        session.1.set_ocr(tab.case_id, tab.store_doc, &text)?;
    }
    session.1.set_review(tab.case_id, review.state())?;
    Ok(())
}

/// Ảnh JPEG của một trang, dùng để hiển thị.
#[tauri::command]
async fn render_page(doc: TabId, index: usize, dpi: f32, app: AppHandle) -> CmdResult<Response> {
    in_background(app, move |app| {
        let tab = tab(&app.state::<Session>(), doc)?;
        let jpeg = app.state::<Engine>().render_page_jpeg(&tab.document, index, dpi).map_err(to_message)?;
        Ok(Response::new(jpeg))
    })
    .await
}

/// Tab của Tài liệu `doc` (khoá chung chỉ giữ trong lúc tra).
fn tab(session: &Session, doc: TabId) -> CmdResult<Arc<Tab>> {
    session.0.lock().unwrap().tab(doc)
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
    EntityType::ALL.iter().map(|&t| EntityTypeView { id: t, name: t.name() }).collect()
}

/// Engine OCR chọn được trong Cài đặt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum OcrChoice {
    Tesseract,
    /// Chỉ có trên macOS.
    AppleVision,
}

/// Các engine OCR của máy này.
struct OcrEngines {
    tesseract: Tesseract,
    /// Lỗi khi không dùng được trên máy này (không phải macOS, hoặc Vision không
    /// đọc được tiếng Việt).
    vision: Result<AppleVision, String>,
}

impl OcrEngines {
    fn get(&self, choice: OcrChoice) -> engine::Result<&dyn OcrEngine> {
        match choice {
            OcrChoice::Tesseract => Ok(&self.tesseract),
            OcrChoice::AppleVision => {
                self.vision.as_ref().map(|v| v as &dyn OcrEngine).map_err(|e| engine::Error::Ocr(e.clone()))
            }
        }
    }
}

#[derive(Serialize)]
struct OcrEngineView {
    id: OcrChoice,
    name: &'static str,
    /// Lý do không dùng được trên máy này; `None` khi dùng được.
    unavailable: Option<String>,
}

/// Các engine OCR để chọn trong Cài đặt. Ngoài macOS không có Apple Vision, nên
/// giao diện không hiện lựa chọn nào.
#[tauri::command]
fn ocr_engines(engines: State<OcrEngines>) -> Vec<OcrEngineView> {
    let tesseract = OcrEngineView { id: OcrChoice::Tesseract, name: "Tesseract", unavailable: None };
    let vision = OcrEngineView {
        id: OcrChoice::AppleVision,
        name: "Apple Vision",
        unavailable: engines.vision.as_ref().err().cloned(),
    };
    if cfg!(target_os = "macos") { vec![tesseract, vision] } else { vec![tesseract] }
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
    /// Vai trò tố tụng của Người; `None` khi chưa gán (Thực thể khác luôn `None`).
    role: Option<String>,
    /// Màu che đã áp dụng (đã tính mặc định: Người vàng, còn lại đen).
    color: RedactionColor,
    value: String,
    mention_count: usize,
    first_page: usize,
    /// Thứ tự xuất hiện đầu tiên trên cả Tài liệu (0 là sớm nhất), để xếp phẳng.
    appearance: usize,
    /// Theo thứ tự đọc, để Duyệt từng Lần nhắc.
    mentions: Vec<MentionView>,
    /// Số Lần nhắc Chưa chắc.
    needs_review: usize,
}

#[derive(Serialize)]
struct MentionView {
    text: String,
    page: usize,
    needs_review: bool,
    /// Chữ quanh Lần nhắc trên trang: `before` + `text` + `after` đọc liền.
    before: String,
    after: String,
    /// Lần nhắc Chưa chắc: các Thực thể nó có thể thuộc về (kể cả Thực thể đang
    /// giữ nó), để người dùng chọn. Lần nhắc chắc chắn: rỗng.
    possible_owners: Vec<EntityId>,
}

/// Những gì màn Duyệt cần: danh sách Thực thể, các Vùng che có Tên nhãn để vẽ, vị
/// trí các Lần nhắc của Thực thể Giữ lại (không che, chỉ đánh dấu khi Duyệt),
/// các Vùng che vẽ tay chưa gắn Thực thể, và có Hoàn tác, Làm lại được không.
/// Khi OCR chưa xong hoặc thất bại thì chỉ có Vùng che vẽ tay. Thực thể, Vùng
/// che và trang tính trên cả Hồ sơ (nhiều Tài liệu); giao diện lọc theo Tài
/// liệu đang xem (`documents`).
#[derive(Serialize)]
struct CaseView {
    entities: Vec<EntityView>,
    regions: Vec<LabeledRegion>,
    kept_regions: Vec<LabeledRegion>,
    manual_regions: Vec<ManualRegion>,
    /// Các Tài liệu của Hồ sơ, theo thứ tự thêm vào (`start` là trang đầu, `end`
    /// là sau trang cuối, tính theo toàn Hồ sơ dùng chung).
    documents: Vec<CaseDocumentView>,
    /// `None` khi OCR chưa xong (chưa có Hồ sơ).
    person_redaction: Option<PersonRedaction>,
    /// Đang đánh dấu Dữ liệu chuẩn: không Đề xuất, không Che đồng loạt.
    marking_ground_truth: bool,
    /// Người chờ Tài liệu nhắc tới (ghi tên trước, thêm Tài liệu sau).
    wanted: Vec<WantedPersonView>,
    /// Còn gì để Xoá hết chỗ che (Thực thể, Vùng che, hay chỗ đã xoá).
    can_clear: bool,
    can_undo: bool,
    can_redo: bool,
}

/// Một Tài liệu của Hồ sơ trong màn Duyệt.
#[derive(Serialize)]
struct CaseDocumentView {
    id: engine::DocumentId,
    name: String,
    start: usize,
    end: usize,
    has_text: bool,
}

/// Người chờ Tài liệu nhắc tới: tên + vai trò do người dùng ghi trước.
#[derive(Serialize)]
struct WantedPersonView {
    name: String,
    role: Option<String>,
}

/// Kết quả Hoàn tác / Làm lại: màn Duyệt mới và các tab có Bản đã che đổi theo
/// (kể cả tab hiện tại), để giao diện chuyển tới.
#[derive(Serialize)]
struct ReviewChanged {
    view: CaseView,
    changed_tabs: Vec<TabId>,
}

fn view(review: &Review) -> CaseView {
    let state = review.state();
    let case = state.case();
    // OCR xong mọi Tài liệu mới có Tên nhãn đầy đủ.
    let ocr_done = case.documents().iter().all(|d| d.has_text);
    CaseView {
        entities: entity_views(case),
        regions: case.redaction_plan(&[]).regions,
        kept_regions: case.kept_regions(),
        manual_regions: state.manual_regions().to_vec(),
        documents: case
            .documents()
            .into_iter()
            .map(|d| CaseDocumentView {
                id: d.id,
                name: d.name,
                start: d.pages.start,
                end: d.pages.end,
                has_text: d.has_text,
            })
            .collect(),
        person_redaction: ocr_done.then(|| case.person_redaction()),
        marking_ground_truth: case.marking_ground_truth(),
        wanted: case.wanted().iter().map(|w| WantedPersonView { name: w.name.clone(), role: w.role.clone() }).collect(),
        can_clear: state.can_clear(),
        can_undo: review.can_undo(),
        can_redo: review.can_redo(),
    }
}

fn entity_views(case: &Case) -> Vec<EntityView> {
    case.entities()
        .into_iter()
        .map(|e| EntityView {
            appearance: e.appearance,
            kept: e.kept,
            suggested: e.suggested,
            category: e.category,
            custom_label: e.custom_label,
            role: e.role,
            color: e.color,
            first_page: e.mentions.first().map_or(0, Mention::first_page),
            mention_count: e.mentions.len(),
            needs_review: e.needs_review.iter().filter(|r| **r).count(),
            mentions: e
                .mentions
                .iter()
                .zip(&e.needs_review)
                .enumerate()
                .map(|(index, (m, &needs_review))| {
                    let context = m.context(case.text());
                    let at = MentionRef { entity: e.id, index };
                    let possible_owners =
                        if needs_review { case.possible_owners(at).unwrap_or_default() } else { Vec::new() };
                    MentionView {
                        text: m.text.clone(),
                        page: m.first_page(),
                        needs_review,
                        before: context.before,
                        after: context.after,
                        possible_owners,
                    }
                })
                .collect(),
            id: e.id,
            entity_type: e.entity_type,
            label: e.label,
            value: e.value,
        })
        .collect()
}

/// Một thao tác Duyệt trên Tài liệu `doc` (một bước Hoàn tác) rồi trả về màn
/// Duyệt mới. Xong thì lưu vào kho.
fn change(session: &Session, doc: TabId, f: impl FnOnce(&mut ReviewState) -> engine::Result<()>) -> CmdResult<CaseView> {
    let view = with_review(session, doc, |r| {
        r.change(f).map_err(to_message)?;
        Ok(view(r))
    })?;
    persist(session, doc).map_err(to_message)?;
    Ok(view)
}

/// Như [`change`], cho thao tác chỉ đổi Hồ sơ (cần OCR xong).
fn change_case(session: &Session, doc: TabId, f: impl FnOnce(&mut Case) -> engine::Result<()>) -> CmdResult<CaseView> {
    let case_doc = tab(session, doc)?.case_doc;
    change(session, doc, |s| f(case_with_text(s, case_doc)?))
}

/// Hồ sơ của tab, khi Tài liệu `case_doc` của tab đã OCR xong.
fn case_with_text(s: &mut ReviewState, case_doc: engine::DocumentId) -> engine::Result<&mut Case> {
    if s.case().has_text(case_doc) { Ok(s.case_mut()) } else { Err(engine::Error::NoOcrText) }
}

fn with_review<T>(session: &Session, doc: TabId, f: impl FnOnce(&mut Review) -> CmdResult<T>) -> CmdResult<T> {
    let tab = tab(session, doc)?;
    let mut review = tab.review.lock().unwrap();
    f(&mut review)
}

/// Đọc Hồ sơ của Tài liệu `doc` (cần OCR xong).
fn with_case<T>(session: &Session, doc: TabId, f: impl FnOnce(&Case) -> T) -> CmdResult<T> {
    let case_doc = tab(session, doc)?.case_doc;
    with_review(session, doc, |r| {
        let case = r.state().case();
        if case.has_text(case_doc) { Ok(f(case)) } else { Err(to_message(engine::Error::NoOcrText)) }
    })
}

#[tauri::command]
fn case_view(doc: TabId, session: State<Session>) -> CmdResult<CaseView> {
    with_review(&session, doc, |r| Ok(view(r)))
}

/// Hoàn tác thao tác Duyệt gần nhất của Tài liệu `doc`. Xong thì lưu vào kho;
/// trả về các tab có Bản đã che đổi theo, để giao diện chuyển tới.
#[tauri::command]
fn undo(doc: TabId, session: State<Session>) -> CmdResult<ReviewChanged> {
    let tab = tab(&session, doc)?;
    let (view, changed) = with_review(&session, doc, |r| {
        let changed = r.undo().unwrap_or_default();
        Ok((view(r), changed))
    })?;
    persist(&session, doc).map_err(to_message)?;
    Ok(ReviewChanged { view, changed_tabs: changed_tabs(&session, tab.case_id, &changed) })
}

/// Làm lại thao tác Duyệt vừa hoàn tác. Xong thì lưu vào kho; trả về các tab
/// có Bản đã che đổi theo.
#[tauri::command]
fn redo(doc: TabId, session: State<Session>) -> CmdResult<ReviewChanged> {
    let tab = tab(&session, doc)?;
    let (view, changed) = with_review(&session, doc, |r| {
        let changed = r.redo().unwrap_or_default();
        Ok((view(r), changed))
    })?;
    persist(&session, doc).map_err(to_message)?;
    Ok(ReviewChanged { view, changed_tabs: changed_tabs(&session, tab.case_id, &changed) })
}

/// Các tab của Hồ sơ `case_id` mà Bản đã che đổi theo (`changed` là các Tài
/// liệu trong Hồ sơ): kể cả tab hiện tại, xếp theo thứ tự Tài liệu trong Hồ sơ
/// để Hoàn tác nhiều tab thì chuyển tới tab đầu tiên đổi theo một cách ổn định.
fn changed_tabs(session: &Session, case_id: StoredCaseId, changed: &[engine::DocumentId]) -> Vec<TabId> {
    let s = session.0.lock().unwrap();
    let order: std::collections::HashMap<engine::DocumentId, usize> = s
        .tabs
        .values()
        .find(|t| t.case_id == case_id)
        .map(|t| {
            t.review
                .lock()
                .unwrap()
                .state()
                .case()
                .documents()
                .into_iter()
                .enumerate()
                .map(|(i, d)| (d.id, i))
                .collect()
        })
        .unwrap_or_default();
    let mut tabs: Vec<(usize, TabId)> = s
        .tabs
        .iter()
        .filter(|(_, t)| t.case_id == case_id && changed.contains(&t.case_doc))
        .map(|(&doc, t)| (order.get(&t.case_doc).copied().unwrap_or(usize::MAX), doc))
        .collect();
    tabs.sort_by_key(|(pos, _)| *pos);
    tabs.into_iter().map(|(_, doc)| doc).collect()
}

/// Vẽ một Vùng che tay (chưa gắn Thực thể; vẽ được cả khi OCR chưa xong).
#[tauri::command]
fn add_manual_region(doc: TabId, region: ManualRegion, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |s| {
        s.add_manual_region(region);
        Ok(())
    })
}

/// Kéo hoặc đổi cỡ Vùng che vẽ tay (gửi một lần khi thả chuột: một bước Hoàn tác).
#[tauri::command]
fn update_manual_region(doc: TabId, region: ManualRegion, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |s| {
        s.update_manual_region(region);
        Ok(())
    })
}

#[tauri::command]
fn remove_manual_region(doc: TabId, id: String, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |s| {
        s.remove_manual_region(&id);
        Ok(())
    })
}

/// Xoá hết chỗ che của Tài liệu: về như lúc vừa OCR xong (một bước Hoàn tác).
#[tauri::command]
fn clear(doc: TabId, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |s| {
        s.clear();
        Ok(())
    })
}

/// Bấm Đề xuất che: thêm Đề xuất thuộc các Nhãn che `types` thành Thực thể rồi
/// Che đồng loạt, giữ nguyên Thực thể đã có (bấm lại để chọn thêm Nhãn che);
/// `seals`: đặt cả Vùng che lên các con dấu (trừ chỗ đã che hay đã xoá). OCR thất
/// bại thì chỉ Đề xuất con dấu được. Chạy nền vì Che đồng loạt tìm khắp Tài liệu,
/// và chạy trên bản sao Hồ sơ để trong lúc đó các thao tác khác (chạy trên luồng
/// của cửa sổ) không phải chờ khoá. Hồ sơ bị sửa trong lúc Đề xuất thì không ghi
/// đè, báo bấm lại.
#[tauri::command]
async fn suggest(doc: TabId, types: Vec<EntityType>, seals: bool, app: AppHandle) -> CmdResult<CaseView> {
    in_background(app, move |app| {
        let session = app.state::<Session>();
        let case_doc = tab(&session, doc)?.case_doc;
        let before = with_review(&session, doc, |r| Ok(r.state().case().clone()))?;
        let suggested = if types.is_empty() {
            None
        } else {
            let mut case = before.clone();
            case.suggest_and_propagate(case_doc, &types).map_err(to_message)?;
            Some(case)
        };
        let found = if seals {
            app.state::<Engine>().find_seals_in(&tab(&session, doc)?.document).map_err(to_message)?
        } else {
            Vec::new()
        };
        with_review(&session, doc, |r| {
            if r.state().case() != &before {
                return Err("Hồ sơ vừa được sửa trong lúc Đề xuất; hãy bấm Đề xuất che lại".into());
            }
            r.change(|s| {
                if let Some(case) = suggested {
                    *s.case_mut() = case;
                }
                s.suggest_seals(found);
                Ok(())
            })
            .map_err(to_message)?;
            Ok(view(r))
        })?;
        persist(&session, doc).map_err(to_message)?;
        with_review(&session, doc, |r| Ok(view(r)))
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
fn page_words(doc: TabId, page: usize, session: State<Session>) -> CmdResult<Vec<WordView>> {
    with_case(&session, doc, |c| {
        let words = c.text().pages.get(page).map_or(&[][..], |p| &p.words[..]);
        words.iter().enumerate().map(|(index, w)| WordView { index, text: w.text.clone(), bbox: w.bbox }).collect()
    })
}

#[tauri::command]
fn search(doc: TabId, query: String, options: SearchOptions, session: State<Session>) -> CmdResult<Vec<SearchResult>> {
    with_case(&session, doc, |c| c.search(&query, options))
}

/// Các Thực thể khớp gần đúng `query` (chữ gõ để lọc, hay chữ vừa bôi đen),
/// giống nhất trước: để gợi ý Thực thể cần gắn.
#[tauri::command]
fn find_entities(doc: TabId, query: String, kind: QueryKind, session: State<Session>) -> CmdResult<Vec<EntityMatch>> {
    with_case(&session, doc, |c| c.find_entities(&query, kind))
}

#[tauri::command]
/// `declined`: các kết quả tìm kiếm người dùng đã bỏ chọn, để Che đồng loạt không gắn vào đó.
fn add_mentions(
    doc: TabId,
    target: Target,
    mentions: Vec<Mention>,
    details: Option<NewEntityDetails>,
    declined: Option<Vec<Mention>>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| {
        c.decline(declined.unwrap_or_default());
        attach(c, target, details, |c, t| c.add_mentions(t, mentions))
    })
}

/// Gắn Vùng che vẽ tay `id` vào Thực thể: Vùng che rời danh sách vẽ tay, thành
/// một Lần nhắc (cùng một bước Hoàn tác).
#[tauri::command]
fn attach_manual_region(
    doc: TabId,
    id: String,
    target: Target,
    details: Option<NewEntityDetails>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    let case_doc = tab(&session, doc)?.case_doc;
    change(&session, doc, |s| {
        let region = s.take_manual_region(&id)?;
        attach(case_with_text(s, case_doc)?, target, details, |c, t| c.add_region(t, region))
    })
}

/// Chi tiết cho Thực thể mới: Nhãn che tự đặt (Nhãn che Khác) và Tên nhãn tuỳ chỉnh.
#[derive(serde::Deserialize, Default)]
struct NewEntityDetails {
    category: Option<String>,
    custom_label: Option<String>,
}

/// Gắn vào Thực thể; với Thực thể mới thì kiểm tra Tên nhãn tuỳ chỉnh trước khi tạo
/// (không tạo rồi mới xoá), rồi đặt Nhãn che tự đặt và Tên nhãn. Khu vực mới ở
/// cùng nơi với một Khu vực đã có thì engine gắn vào Khu vực đó: chỉ đổi Tên
/// nhãn tuỳ chỉnh của nó khi người dùng có gõ.
fn attach(
    c: &mut Case,
    target: Target,
    details: Option<NewEntityDetails>,
    add: impl FnOnce(&mut Case, Target) -> engine::Result<EntityId>,
) -> engine::Result<()> {
    let new_entity = matches!(target, Target::New { .. });
    let details = details.filter(|_| new_entity).unwrap_or_default();
    let custom = details.custom_label.as_deref().map(str::trim).filter(|l| !l.is_empty());
    let before: Vec<EntityId> = c.entities().iter().map(|e| e.id).collect();
    if let Some(label) = custom {
        c.check_label_free(None, label)?;
    }
    let id = add(c, target)?;
    let created = new_entity && !before.contains(&id);
    if created && let Some(category) = &details.category {
        c.set_category(id, category)?;
    }
    if created || custom.is_some() {
        c.set_custom_label(id, custom)?;
    }
    // Thực thể mới: Che đồng loạt các Lần nhắc khác của nó (và Tên gọi, với
    // Người), trừ khi đang đánh dấu Dữ liệu chuẩn.
    if new_entity {
        c.propagate_after_new_entity();
    }
    Ok(())
}

/// Gộp Thực thể `from` vào `into`.
#[tauri::command]
fn merge_entities(doc: TabId, from: EntityId, into: EntityId, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.merge(from, into))
}

/// Gộp nhiều Thực thể `ids` vào `into` cùng lúc (một bước Hoàn tác).
#[tauri::command]
fn merge_entities_many(doc: TabId, ids: Vec<EntityId>, into: EntityId, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.merge_many(&ids, into))
}

/// Đổi Nhãn che cho nhiều Thực thể cùng lúc (một bước Hoàn tác).
#[tauri::command]
fn set_entity_type_many(
    doc: TabId,
    ids: Vec<EntityId>,
    entity_type: EntityType,
    session: State<Session>,
) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.set_entity_type_many(&ids, entity_type))
}

/// Tách các Lần nhắc ở vị trí `indices` của Thực thể `id` thành Thực thể mới.
#[tauri::command]
fn split_entity(doc: TabId, id: EntityId, indices: Vec<usize>, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.split(id, &indices).map(|_| ()))
}

/// Sửa Nhãn che, Nhãn che tự đặt (Nhãn che Khác) và Tên nhãn tuỳ chỉnh của Thực thể cùng lúc.
#[tauri::command]
fn edit_entity(
    doc: TabId,
    id: EntityId,
    entity_type: EntityType,
    category: Option<String>,
    custom_label: Option<String>,
    session: State<Session>,
) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.edit_entity(id, entity_type, category.as_deref(), custom_label.as_deref()))
}

/// Gán vai trò tố tụng cho Thực thể (giao diện chỉ cho Người); rỗng thì xoá.
/// Một lần gán là một bước Hoàn tác.
#[tauri::command]
fn set_entity_role(doc: TabId, id: EntityId, role: Option<String>, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.set_role(id, role.as_deref()))
}

/// Đặt màu che cho Thực thể (5 preset). Một lần đổi là một bước Hoàn tác.
#[tauri::command]
fn set_entity_color(doc: TabId, id: EntityId, color: RedactionColor, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.set_color(id, color))
}

/// Ghi tên một Người để chờ: thêm Tài liệu (hay OCR xong) nhắc tới thì tự nở
/// thành Thực thể. Không cần OCR xong. Một lần ghi là một bước Hoàn tác.
#[tauri::command]
fn add_wanted_person(doc: TabId, name: String, role: Option<String>, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |s| s.case_mut().add_wanted(&name, role.as_deref()))
}

/// Bỏ một người chờ (gõ sai tên, không cần nữa).
#[tauri::command]
fn remove_wanted_person(doc: TabId, name: String, session: State<Session>) -> CmdResult<CaseView> {
    change(&session, doc, |s| s.case_mut().remove_wanted(&name))
}

/// Đọc/sửa danh sách chờ của Hồ sơ: dùng Hồ sơ trong RAM nếu còn tab mở (một
/// bước Hoàn tác, lưu kho), không thì đọc thẳng kho (Hồ sơ chưa có Tài liệu
/// nào nên không có tab).
fn with_case_wanted<T>(
    app: &AppHandle,
    case: StoredCaseId,
    f: impl FnOnce(&mut Case) -> engine::Result<T>,
) -> CmdResult<(T, Vec<WantedPersonView>)> {
    let session = app.state::<Session>();
    let to_view = |people: &[engine::WantedPerson]| {
        people.iter().map(|w| WantedPersonView { name: w.name.clone(), role: w.role.clone() }).collect()
    };
    let open_doc = session.0.lock().unwrap().tabs.iter().find(|(_, t)| t.case_id == case).map(|(doc, _)| *doc);
    if let Some(doc) = open_doc {
        let tab = tab(&session, doc)?;
        let mut review = tab.review.lock().unwrap();
        let out = review.change(|s| f(s.case_mut())).map_err(to_message)?;
        let wanted = to_view(review.state().case().wanted());
        drop(review);
        persist(&session, doc).map_err(to_message)?;
        return Ok((out, wanted));
    }
    let reopened = session.1.open_case(case).map_err(to_message)?;
    let mut state = reopened.review.unwrap_or_default();
    let out = f(state.case_mut()).map_err(to_message)?;
    session.1.set_review(case, &state).map_err(to_message)?;
    Ok((out, to_view(state.case().wanted())))
}

/// Đọc danh sách chờ của Hồ sơ (dùng khi Hồ sơ chưa có Tài liệu nào).
#[tauri::command]
fn case_wanted(case: StoredCaseId, app: AppHandle) -> CmdResult<Vec<WantedPersonView>> {
    with_case_wanted(&app, case, |_| Ok(())).map(|(_, wanted)| wanted)
}

/// Ghi tên một Người để chờ cho cả Hồ sơ (dùng khi Hồ sơ chưa có Tài liệu nào).
#[tauri::command]
fn add_case_wanted(case: StoredCaseId, name: String, role: Option<String>, app: AppHandle) -> CmdResult<Vec<WantedPersonView>> {
    with_case_wanted(&app, case, |c| c.add_wanted(&name, role.as_deref())).map(|(_, wanted)| wanted)
}

/// Bỏ một người chờ của cả Hồ sơ.
#[tauri::command]
fn remove_case_wanted(case: StoredCaseId, name: String, app: AppHandle) -> CmdResult<Vec<WantedPersonView>> {
    with_case_wanted(&app, case, |c| c.remove_wanted(&name)).map(|(_, wanted)| wanted)
}

/// Người dùng chọn Lần nhắc `at` là của Thực thể `to` (có thể chính Thực thể
/// đang giữ nó): hết Chưa chắc.
#[tauri::command]
fn move_mention(doc: TabId, at: MentionRef, to: EntityId, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.move_mention(at, to))
}

#[tauri::command]
fn remove_mention(doc: TabId, at: MentionRef, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.remove_mention(at))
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
fn save_ground_truth(doc: TabId, output: PathBuf, session: State<Session>) -> CmdResult<()> {
    let tab = tab(&session, doc)?;
    let truth = with_case(&session, doc, |c| c.ground_truth(&document_name(&tab.path)))?.map_err(to_message)?;
    let json = serde_json::to_vec_pretty(&truth).map_err(to_message)?;
    std::fs::write(output, json).map_err(to_message)
}

/// Mở Dữ liệu chuẩn của Tài liệu `doc` để sửa tiếp (thay các Thực thể hiện có;
/// Hoàn tác được), ở chế độ đánh dấu Dữ liệu chuẩn.
#[tauri::command]
fn open_ground_truth(doc: TabId, input: PathBuf, session: State<Session>) -> CmdResult<CaseView> {
    let truth = GroundTruth::from_json(&std::fs::read(&input).map_err(to_message)?).map_err(to_message)?;
    let current = document_name(&tab(&session, doc)?.path);
    if truth.document != current {
        return Err(format!("đây là dữ liệu chuẩn của {}, không phải của {current}", truth.document));
    }
    change_case(&session, doc, |c| c.load_ground_truth(&truth))
}

/// Bật, tắt chế độ đánh dấu Dữ liệu chuẩn của Tài liệu `doc` (không phải một
/// bước Hoàn tác). Chỉ bật được khi Hồ sơ chưa có Thực thể nào. Đổi chế độ thì
/// lưu vào kho.
#[tauri::command]
fn set_marking_ground_truth(doc: TabId, on: bool, session: State<Session>) -> CmdResult<CaseView> {
    let view = with_review(&session, doc, |r| {
        r.set_marking_ground_truth(on).map_err(to_message)?;
        Ok(view(r))
    })?;
    persist(&session, doc).map_err(to_message)?;
    Ok(view)
}

/// Che cả họ tên hay Che Tên gọi cho mọi Người của Tài liệu `doc`.
#[tauri::command]
fn set_person_redaction(doc: TabId, style: PersonRedaction, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| {
        c.set_person_redaction(style);
        Ok(())
    })
}

/// Bật/tắt Giữ lại: Thực thể Giữ lại không bị che và không chiếm số Tên nhãn.
#[tauri::command]
fn set_kept(doc: TabId, id: EntityId, kept: bool, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.set_kept(id, kept))
}

/// Giữ lại hay Che lại nhiều Thực thể cùng lúc (một bước Hoàn tác).
#[tauri::command]
fn set_kept_many(doc: TabId, ids: Vec<EntityId>, kept: bool, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.set_kept_many(&ids, kept))
}

#[tauri::command]
fn remove_entity(doc: TabId, id: EntityId, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| {
        c.remove_entity(id);
        Ok(())
    })
}

/// Xoá nhiều Thực thể cùng lúc (một bước Hoàn tác).
#[tauri::command]
fn remove_entities(doc: TabId, ids: Vec<EntityId>, session: State<Session>) -> CmdResult<CaseView> {
    change_case(&session, doc, |c| c.remove_entities(&ids))
}

#[tauri::command]
fn default_output_path(input: PathBuf) -> PathBuf {
    engine::redacted_output_path(&input)
}

/// Một file sẽ ghi khi "Xuất tất cả".
#[derive(Serialize)]
struct TargetFile {
    path: PathBuf,
    /// Đã có file trùng tên: hỏi trước khi ghi đè.
    exists: bool,
}

/// Bản đã che của `input` khi "Xuất tất cả" vào thư mục `dir`, cùng Bảng đối chiếu
/// định dạng `table_format` khi Cài đặt bật xuất kèm.
#[derive(Serialize)]
struct ExportTarget {
    #[serde(flatten)]
    pdf: TargetFile,
    table: Option<TargetFile>,
}

#[tauri::command]
fn export_target(dir: PathBuf, input: PathBuf, table_format: Option<TableFormat>) -> ExportTarget {
    let in_dir = |path: PathBuf| {
        let path = dir.join(path.file_name().map(PathBuf::from).unwrap_or_default());
        TargetFile { exists: path.exists(), path }
    };
    ExportTarget {
        pdf: in_dir(engine::redacted_output_path(&input)),
        table: table_format.map(|format| in_dir(engine::reference_table_path(&input, format))),
    }
}

/// Bảng đối chiếu mặc định khi xuất từ menu: `<tên gốc>_doi-chieu.<đuôi>` cạnh Tài liệu.
#[tauri::command]
fn default_reference_table_path(input: PathBuf, format: TableFormat) -> PathBuf {
    engine::reference_table_path(&input, format)
}

/// Xuất Bảng đối chiếu của Tài liệu `doc` ra `output`; định dạng theo đuôi file.
/// Nhớ thư mục xuất lần trước của Hồ sơ.
#[tauri::command]
fn export_reference_table(doc: TabId, output: PathBuf, session: State<Session>) -> CmdResult<()> {
    let format = TableFormat::from_path(&output).ok_or_else(|| {
        let names: Vec<String> = TableFormat::ALL.iter().map(|f| format!(".{}", f.extension())).collect();
        format!("Bảng đối chiếu phải là file {}", names.join(", "))
    })?;
    let tab = tab(&session, doc)?;
    // Bảng đối chiếu xuất cho cả Hồ sơ: đặt theo tên Hồ sơ trong kho.
    let name = session.1.case_name(tab.case_id).map_err(to_message)?;
    let table = with_case(&session, doc, |c| c.reference_table(&name))?;
    std::fs::write(&output, table.encode(format).map_err(to_message)?).map_err(to_message)?;
    if let Some(dir) = output.parent() {
        session.1.set_export_dir(tab.case_id, dir).map_err(to_message)?;
    }
    Ok(())
}

/// Xuất Bản đã che: Vùng che vẽ tay cộng các Thực thể, ảnh trang ghi theo
/// `options` (Mẫu xuất trong Cài đặt). Nếu OCR thất bại thì chỉ có Vùng che vẽ
/// tay và không có lớp chữ.
#[tauri::command]
async fn export_redacted(doc: TabId, output: PathBuf, options: ExportOptions, app: AppHandle) -> CmdResult<()> {
    in_background(app, move |app| write_redacted_output(doc, output, &options, app)).await
}

#[derive(Clone, Serialize)]
struct ExportProgress {
    doc: TabId,
    done: usize,
    total: usize,
}

fn write_redacted_output(doc: TabId, output: PathBuf, options: &ExportOptions, app: AppHandle) -> CmdResult<()> {
    let session = app.state::<Session>();
    let tab = tab(&session, doc)?;
    let plan = tab.review.lock().unwrap().state().redaction_plan_for(tab.case_doc).map_err(to_message)?;
    let progress = |done, total| {
        let _ = app.emit("export-progress", ExportProgress { doc, done, total });
    };
    let out = app.state::<Engine>().redact_with_options(&tab.document, &plan, options, &progress).map_err(to_message)?;
    std::fs::write(&output, out).map_err(to_message)?;
    // Nhớ lần xuất để báo "Đã sửa sau lần xuất", và thư mục xuất lần trước
    // của Hồ sơ (ticket 31).
    session.1.set_exported(tab.store_doc, &plan.fingerprint()).map_err(to_message)?;
    if let Some(dir) = output.parent() {
        session.1.set_export_dir(tab.case_id, dir).map_err(to_message)?;
    }
    Ok(())
}

/// Các Hồ sơ đã lưu trong kho, mới sửa lên đầu (màn Hồ sơ ở ticket 32 gọi lệnh
/// này). Không cần Tài liệu nào đang mở.
#[tauri::command]
fn list_cases(session: State<Session>) -> CmdResult<Vec<CaseSummary>> {
    session.1.list_cases().map_err(to_message)
}

/// Tạo một Hồ sơ trống (tên do người dùng đặt). Thêm Tài liệu vào Hồ sơ ở
/// ticket 32; backend hiện mở Tài liệu là tạo Hồ sơ mới luôn.
#[tauri::command]
fn create_case(name: String, person_redaction: PersonRedaction, session: State<Session>) -> CmdResult<StoredCaseId> {
    session.1.create_case(NewCase { name, person_redaction }).map_err(to_message)
}

/// Đổi tên Hồ sơ. Xong thì Hồ sơ này lên đầu danh sách.
#[tauri::command]
fn rename_case(id: StoredCaseId, name: String, session: State<Session>) -> CmdResult<()> {
    session.1.rename_case(id, &name).map_err(to_message)
}

/// Xoá Hồ sơ: đóng các tab đang mở nó (dừng OCR dở), rồi xoá sạch bản sao PDF,
/// kết quả OCR và trạng thái Duyệt của nó khỏi kho.
#[tauri::command]
fn delete_case(id: StoredCaseId, app: AppHandle) -> CmdResult<()> {
    let session = app.state::<Session>();
    let mut s = session.0.lock().unwrap();
    let closing: Vec<TabId> = s.tabs.iter().filter(|(_, t)| t.case_id == id).map(|(&doc, _)| doc).collect();
    for doc in &closing {
        if let Some(tab) = s.tabs.remove(doc) {
            tab.cancel.store(true, Ordering::SeqCst);
        }
        s.queue.remove(*doc);
    }
    queue_changed(&app, s, None);
    session.1.delete_case(id).map_err(to_message)
}

/// Tên Hồ sơ mới từ file đầu tiên: tên file bỏ đuôi.
fn case_name_for(first: &PathBuf) -> String {
    first
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| document_name(first))
}

/// Mở các PDF thành một Hồ sơ mới (tên lấy theo file đầu tiên, sửa được ở màn
/// Hồ sơ): mỗi Tài liệu một tab, dùng chung Thực thể, OCR lần lượt. Mọi PDF
/// phải đọc được trước khi tạo Hồ sơ (không tạo Hồ sơ dở khi file giữa chừng lỗi).
#[tauri::command]
async fn open_documents(
    paths: Vec<PathBuf>,
    ocr_engine: OcrChoice,
    person_redaction: PersonRedaction,
    app: AppHandle,
) -> CmdResult<OpenedCase> {
    in_background(app, move |app| {
        if paths.is_empty() {
            return Err("chưa chọn Tài liệu nào".into());
        }
        // Đọc và nạp mọi PDF trước.
        let mut loaded = Vec::with_capacity(paths.len());
        for path in &paths {
            let bytes = std::fs::read(path).map_err(to_message)?;
            let document = app.state::<Engine>().load(bytes.clone()).map_err(to_message)?;
            loaded.push((path.clone(), bytes, document));
        }
        let session = app.state::<Session>();
        let name = case_name_for(&loaded[0].0);
        let case_id = session.1.create_case(NewCase { name: name.clone(), person_redaction }).map_err(to_message)?;
        let review = Arc::new(Mutex::new(Review::new({
            let mut case = Case::empty();
            case.set_person_redaction(person_redaction);
            case
        })));
        let mut s = session.0.lock().unwrap();
        let mut tabs = Vec::with_capacity(loaded.len());
        for (path, bytes, document) in loaded {
            let pages = document.pages().to_vec();
            let doc_name = document_name(&path);
            let store_doc = session
                .1
                .add_document(case_id, NewDocument { name: doc_name.clone(), pdf: bytes, pages: pages.len() })
                .map_err(to_message)?;
            let case_doc =
                review.lock().unwrap().add_document_awaiting_ocr(doc_name.clone(), &pages).map_err(to_message)?;
            s.next_id += 1;
            let doc = TabId(s.next_id);
            // Kho và Hồ sơ trong RAM nhận Tài liệu cùng thứ tự nên ánh xạ khớp nhau.
            s.tabs.insert(
                doc,
                Arc::new(Tab {
                    path,
                    document,
                    review: review.clone(),
                    case_doc,
                    case_id,
                    store_doc,
                    ocr_engine,
                    cancel: AtomicBool::new(false),
                }),
            );
            tabs.push(OpenedTab { doc, engine_doc: case_doc, name: doc_name, pages, needs_ocr: true, already_open: false });
        }
        session.1.set_review(case_id, review.lock().unwrap().state()).map_err(to_message)?;
        // Xếp mọi Tài liệu vào hàng đợi; Tài liệu đầu chạy ngay khi hàng rảnh.
        let mut next = None;
        for t in &tabs {
            next = next.or_else(|| s.queue.push(t.doc));
        }
        queue_changed(&app, s, next);
        Ok(OpenedCase { case: case_id, name, tabs, already_open: false })
    })
    .await
}

/// Mở một Hồ sơ đã lưu: mỗi Tài liệu một tab, dùng chung một `Review` dựng từ
/// trạng thái đã lưu (Thực thể, Lần nhắc, Vùng che, chỗ Chưa chắc, Cách che
/// Người). Tài liệu nào chưa OCR xong thì OCR lại từ đầu (kết quả OCR trong
/// kho lệch với trạng thái đã lưu thì gắn lại cho khớp). Hồ sơ đã có tab thì về
/// các tab đó. `ocr_engine`: engine OCR chọn trong Cài đặt, dùng khi phải OCR lại.
#[tauri::command]
async fn open_case(id: StoredCaseId, ocr_engine: OcrChoice, app: AppHandle) -> CmdResult<OpenedCase> {
    in_background(app, move |app| {
        let session = app.state::<Session>();
        {
            let s = session.0.lock().unwrap();
            let open: Vec<OpenedTab> = s
                .tabs
                .iter()
                .filter(|(_, t)| t.case_id == id)
                .map(|(&doc, t)| OpenedTab {
                    doc,
                    engine_doc: t.case_doc,
                    name: document_name(&t.path),
                    pages: t.document.pages().to_vec(),
                    needs_ocr: false,
                    already_open: true,
                })
                .collect();
            if !open.is_empty() {
                let name = session.1.case_name(id).map_err(to_message)?;
                return Ok(OpenedCase { case: id, name, tabs: open, already_open: true });
            }
        }
        let reopened = session.1.open_case(id).map_err(to_message)?;
        // Nạp mọi bản sao PDF trước.
        let mut loaded = Vec::with_capacity(reopened.documents.len());
        for stored in &reopened.documents {
            let pdf = session.1.document_pdf(stored.id).map_err(to_message)?;
            let document = app.state::<Engine>().load(pdf).map_err(to_message)?;
            loaded.push((stored, document));
        }
        // Dựng Hồ sơ: trạng thái đã lưu, gắn lại kết quả OCR nào còn thiếu.
        let review = Arc::new(Mutex::new(match reopened.review {
            Some(state) => Review::from_state(state),
            None => {
                let mut case = Case::empty();
                case.set_person_redaction(reopened.person_redaction);
                Review::new(case)
            }
        }));
        {
            let mut review = review.lock().unwrap();
            let engine_docs = review.state().case().documents();
            if engine_docs.len() > loaded.len() {
                return Err("trạng thái đã lưu nhiều Tài liệu hơn trong kho".into());
            }
            for ((stored, _document), engine) in loaded.iter().zip(&engine_docs) {
                if stored.name != engine.name {
                    return Err("trạng thái đã lưu không khớp Tài liệu trong kho".into());
                }
                // Kho có OCR mà trạng thái đã lưu chưa có (tắt app giữa hai lần
                // lưu): gắn lại để mở tiếp, không OCR lại.
                if stored.ocr.is_some() && !review.state().case().has_text(engine.id) {
                    let text = stored.ocr.clone().expect("vừa kiểm tra");
                    review.set_document_text(engine.id, text).map_err(to_message)?;
                }
            }
            // Tài liệu có trong kho nhưng chưa vào trạng thái đã lưu (tắt app
            // giữa lúc thêm Tài liệu): thêm vào Hồ sơ (giữ chỗ để OCR, hay gắn
            // luôn OCR nếu đã xong), rồi lưu lại ở lần thay đổi tới.
            for (stored, document) in loaded.iter().skip(engine_docs.len()) {
                if let Some(text) = &stored.ocr {
                    review
                        .state_mut()
                        .case_mut()
                        .add_document(stored.name.clone(), text.clone())
                        .map_err(to_message)?;
                } else {
                    review
                        .add_document_awaiting_ocr(stored.name.clone(), &document.pages())
                        .map_err(to_message)?;
                }
            }
        }
        // Hồ sơ đã xuất từ bản trước khi có Màu che hoặc trước khi tẩy mực đỏ
        // con dấu: vân tay xuất cũ khớp cách tính cũ — ghi lại theo cách mới
        // ngay khi mở, để sau này đổi gì vẫn báo "Đã sửa sau lần xuất" chứ
        // không dính vân tay cũ mãi.
        {
            let review = review.lock().unwrap();
            let state = review.state();
            for (stored, engine) in reopened.documents.iter().zip(state.case().documents()) {
                let engine::store::ExportInfo::Exported { fingerprint } = &stored.export else { continue };
                let Ok(plan) = state.redaction_plan_for(engine.id) else { continue };
                let current = plan.fingerprint();
                if fingerprint != &current
                    && (fingerprint == &plan.legacy_fingerprint()
                        || state.matches_legacy_seal_export(engine.id, fingerprint))
                {
                    session.1.set_exported(stored.id, &current).map_err(to_message)?;
                }
            }
        }
        let mut s = session.0.lock().unwrap();
        let mut tabs = Vec::with_capacity(loaded.len());
        let mut next = None;
        // Hồ sơ trong RAM nhận Tài liệu cùng thứ tự với kho nên ánh xạ khớp nhau.
        let engine_docs = review.lock().unwrap().state().case().documents();
        for ((stored, document), engine) in loaded.into_iter().zip(engine_docs) {
            let pages = document.pages().to_vec();
            let needs_ocr = !review.lock().unwrap().state().case().has_text(engine.id);
            s.next_id += 1;
            let doc = TabId(s.next_id);
            s.tabs.insert(
                doc,
                Arc::new(Tab {
                    // Đường dẫn gốc không lưu trong kho (file gốc có thể đã bị
                    // chuyển chỗ hay xoá; mở lại dùng bản sao trong kho): giữ
                    // tên file để đặt tên Dữ liệu chuẩn và Bảng đối chiếu như cũ.
                    path: PathBuf::from(&stored.name),
                    document,
                    review: review.clone(),
                    case_doc: engine.id,
                    case_id: id,
                    store_doc: stored.id,
                    ocr_engine,
                    cancel: AtomicBool::new(false),
                }),
            );
            if needs_ocr {
                next = next.or_else(|| s.queue.push(doc));
            }
            tabs.push(OpenedTab {
                doc,
                engine_doc: engine.id,
                name: stored.name.clone(),
                pages,
                needs_ocr,
                already_open: false,
            });
        }
        queue_changed(&app, s, next);
        Ok(OpenedCase { case: id, name: reopened.name, tabs, already_open: false })
    })
    .await
}

/// Thêm Tài liệu vào Hồ sơ đang mở: mỗi PDF một tab mới, Che đồng loạt Thực
/// thể đã có vào Tài liệu mới. PDF đã có trong Hồ sơ thì chuyển sang tab của
/// nó. Mọi PDF phải đọc được trước khi thêm.
#[tauri::command]
async fn add_case_documents(
    case: StoredCaseId,
    paths: Vec<PathBuf>,
    ocr_engine: OcrChoice,
    app: AppHandle,
) -> CmdResult<OpenedCase> {
    in_background(app, move |app| {
        if paths.is_empty() {
            return Err("chưa chọn Tài liệu nào".into());
        }
        let session = app.state::<Session>();
        // Lấy Hồ sơ dùng chung đang mở (tab nào của Hồ sơ cũng được).
        let review = session
            .0
            .lock()
            .unwrap()
            .tabs
            .values()
            .find(|t| t.case_id == case)
            .map(|t| t.review.clone());
        // Đọc và nạp mọi PDF trước.
        let mut loaded = Vec::with_capacity(paths.len());
        for path in &paths {
            let bytes = std::fs::read(path).map_err(to_message)?;
            let document = app.state::<Engine>().load(bytes.clone()).map_err(to_message)?;
            loaded.push((path.clone(), bytes, document));
        }
        let review = match review {
            Some(r) => r,
            None => {
                // Hồ sơ chưa có tab nào đang mở: dựng lại từ kho như `open_case`.
                let reopened = session.1.open_case(case).map_err(to_message)?;
                let state = reopened.review.ok_or("Hồ sơ chưa có trạng thái Duyệt")?;
                Arc::new(Mutex::new(Review::from_state(state)))
            }
        };
        let case_id = case;
        let mut s = session.0.lock().unwrap();
        let mut tabs = Vec::with_capacity(loaded.len());
        let mut next = None;
        let mut changed = false;
        for (path, bytes, document) in loaded {
            let pages = document.pages().to_vec();
            let doc_name = document_name(&path);
            let store_doc = session
                .1
                .add_document(case_id, NewDocument { name: doc_name.clone(), pdf: bytes, pages: pages.len() })
                .map_err(to_message)?;
            // PDF đã có: chuyển sang tab của nó.
            if let Some((&existing, t)) = s.tabs.iter().find(|(_, t)| t.case_id == case_id && t.store_doc == store_doc) {
                tabs.push(OpenedTab {
                    doc: existing,
                    engine_doc: t.case_doc,
                    name: document_name(&t.path),
                    pages: t.document.pages().to_vec(),
                    needs_ocr: false,
                    already_open: true,
                });
                continue;
            }
            let case_doc =
                review.lock().unwrap().add_document_awaiting_ocr(doc_name.clone(), &pages).map_err(to_message)?;
            s.next_id += 1;
            let new = TabId(s.next_id);
            s.tabs.insert(
                new,
                Arc::new(Tab {
                    path,
                    document,
                    review: review.clone(),
                    case_doc,
                    case_id,
                    store_doc,
                    ocr_engine,
                    cancel: AtomicBool::new(false),
                }),
            );
            next = next.or_else(|| s.queue.push(new));
            tabs.push(OpenedTab { doc: new, engine_doc: case_doc, name: doc_name, pages, needs_ocr: true, already_open: false });
            changed = true;
        }
        if changed {
            session.1.set_review(case_id, review.lock().unwrap().state()).map_err(to_message)?;
        }
        queue_changed(&app, s, next);
        let name = session.1.case_name(case_id).map_err(to_message)?;
        Ok(OpenedCase { case: case_id, name, tabs, already_open: false })
    })
    .await
}

/// Gỡ Tài liệu của tab `doc` khỏi Hồ sơ: hỏi lại ở giao diện (không Hoàn tác
/// được, Tên nhãn có thể đánh số lại, file gốc không bị xoá). Trả về màn Duyệt
/// của Hồ sơ sau khi gỡ; tab vừa gỡ đã đóng.
#[tauri::command]
fn remove_case_document(doc: TabId, session: State<Session>, app: AppHandle) -> CmdResult<CaseView> {
    let tab = tab(&session, doc)?;
    // Kiểm tra trong RAM trước: Tài liệu không còn thì kho chưa bị đụng tới.
    with_review(&session, doc, |r| {
        r.state().case().document_pages(tab.case_doc).map(|_| ()).map_err(to_message)
    })?;
    // 1) Kho (tỉa trạng thái đã lưu theo đúng thứ tự hiện tại),
    // 2) Hồ sơ trong RAM, 3) lưu lại.
    session.1.remove_document(tab.case_id, tab.store_doc).map_err(to_message)?;
    let view = with_review(&session, doc, |r| {
        r.remove_document(tab.case_doc).map_err(to_message)?;
        Ok(view(r))
    })?;
    persist(&session, doc).map_err(to_message)?;
    let mut s = session.0.lock().unwrap();
    if let Some(t) = s.tabs.remove(&doc) {
        t.cancel.store(true, Ordering::SeqCst);
    }
    s.queue.remove(doc);
    queue_changed(&app, s, None);
    Ok(view)
}

/// Trạng thái xuất của cả Hồ sơ (cho mỗi dòng ở màn danh sách): số Tài liệu đã
/// xuất và số Tài liệu đổi sau lần xuất. Tính từ kế hoạch xuất hiện tại trong
/// kho nên không cần mở tab.
#[derive(Serialize)]
struct CaseExportSummary {
    total: usize,
    exported: usize,
    modified: usize,
}

#[tauri::command]
fn case_export_status(id: StoredCaseId, session: State<Session>) -> CmdResult<CaseExportSummary> {
    let reopened = session.1.open_case(id).map_err(to_message)?;
    let Some(state) = reopened.review else {
        return Ok(CaseExportSummary { total: reopened.documents.len(), exported: 0, modified: 0 });
    };
    let engine_docs = state.case().documents();
    let mut exported = 0;
    let mut modified = 0;
    for (stored, engine) in reopened.documents.iter().zip(&engine_docs) {
        let engine::store::ExportInfo::Exported { fingerprint } = &stored.export else { continue };
        exported += 1;
        modified += usize::from(!state.matches_export_for(engine.id, fingerprint));
    }
    Ok(CaseExportSummary { total: reopened.documents.len(), exported, modified })
}

/// Số chỗ Chưa chắc theo từng Tài liệu của Hồ sơ đang mở (tab `doc` thuộc Hồ
/// sơ đó), để hiện huy hiệu ⚠ trên từng tab. Tính từ trạng thái Duyệt trong
/// RAM nên luôn mới.
#[derive(Serialize)]
struct DocUncertain {
    engine_doc: engine::DocumentId,
    count: usize,
}

#[tauri::command]
fn tab_uncertain_counts(doc: TabId, session: State<Session>) -> CmdResult<Vec<DocUncertain>> {
    let tab = tab(&session, doc)?;
    let review = tab.review.lock().unwrap();
    let case = review.state().case();
    Ok(case
        .documents()
        .into_iter()
        .map(|d| DocUncertain { engine_doc: d.id, count: case.uncertain_places(&d.pages).len() })
        .collect())
}

/// Thư mục xuất lần trước của Hồ sơ (`None`: chưa xuất lần nào): "Xuất tất cả…"
/// mở sẵn thư mục này.
#[tauri::command]
fn last_export_dir(id: StoredCaseId, session: State<Session>) -> CmdResult<Option<String>> {
    Ok(session.1.export_dir(id).map_err(to_message)?.map(|p| p.to_string_lossy().into_owned()))
}

/// Trạng thái xuất của Tài liệu đang mở, để hiện Chưa xuất / Đã xuất / Đã sửa
/// sau lần xuất (màn Hồ sơ ở ticket 32 gọi lệnh này).
#[derive(Serialize)]
struct ExportStatusView {
    /// Đã xuất ít nhất một lần.
    exported: bool,
    /// Hồ sơ đổi sau lần xuất gần nhất.
    modified_since_export: bool,
}

#[tauri::command]
fn export_status(doc: TabId, session: State<Session>) -> CmdResult<ExportStatusView> {
    let tab = tab(&session, doc)?;
    let review = tab.review.lock().unwrap();
    let stored = session.1.export_fingerprint(tab.store_doc).map_err(to_message)?;
    Ok(match stored {
        None => ExportStatusView { exported: false, modified_since_export: false },
        Some(fingerprint) => ExportStatusView {
            exported: true,
            modified_since_export: !review.state().matches_export_for(tab.case_doc, &fingerprint),
        },
    })
}

/// Id của mục "Thoát" trong menu macOS.
#[cfg(target_os = "macos")]
const QUIT_MENU_ID: &str = "thoat";

/// Menu macOS như menu mặc định, trừ "Thoát" (Cmd+Q): mục mặc định thoát thẳng
/// app, không qua sự kiện đóng cửa sổ; mục này đóng cửa sổ, để giao diện hỏi
/// lại khi còn thay đổi chưa xuất.
#[cfg(target_os = "macos")]
fn macos_menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
    let quit = MenuItemBuilder::with_id(QUIT_MENU_ID, "Thoát").accelerator("CmdOrCtrl+Q").build(app)?;
    let app_menu = SubmenuBuilder::new(app, "Ẩn danh hồ sơ")
        .about(None)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .item(&quit)
        .build()?;
    let edit = SubmenuBuilder::new(app, "Sửa").undo().redo().separator().cut().copy().paste().select_all().build()?;
    let window = SubmenuBuilder::new(app, "Cửa sổ").minimize().maximize().separator().close_window().build()?;
    MenuBuilder::new(app).items(&[&app_menu, &edit, &window]).build()
}

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(macos_menu).on_menu_event(|app, event| {
        if event.id() == QUIT_MENU_ID
            && let Some(window) = app.get_webview_window("main")
        {
            let _ = window.close();
        }
    });
    builder
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // PDFium, Tesseract, vie.traineddata: đi kèm bản đã đóng gói, hoặc vendor/ khi dev.
            let resources = app.path().resource_dir().ok().map(|dir| dir.join("bundled"));
            let found = |what| engine::locate(what, resources.as_deref());
            app.manage(Engine::new(&found(Bundled::Pdfium))?);
            app.manage(OcrEngines {
                tesseract: Tesseract::new(found(Bundled::Tesseract), found(Bundled::TessData)),
                vision: AppleVision::new().map_err(|e| e.to_string()),
            });
            // Kho Hồ sơ (ticket 31): một file SQLite trong thư mục dữ liệu của app.
            let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
            std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
            app.manage(Session::with_store(Store::open(&data_dir.join("hoso.sqlite"))?));
            // Cửa sổ tạo ở trạng thái ẩn (tauri.conf.json): dựng sẵn hộp chọn
            // PDF trước (macOS mất vài giây ở lần đầu), rồi mới hiện cửa sổ.
            pdf_picker::warm_up();
            if let Some(window) = app.get_webview_window("main") {
                window.show()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            pick_pdfs,
            open_documents,
            open_case,
            add_case_documents,
            remove_case_document,
            last_export_dir,
            tab_uncertain_counts,
            case_export_status,
            close_document,
            list_cases,
            create_case,
            rename_case,
            delete_case,
            render_page,
            entity_types,
            ocr_engines,
            case_view,
            suggest,
            search,
            find_entities,
            page_words,
            add_mentions,
            attach_manual_region,
            add_manual_region,
            update_manual_region,
            remove_manual_region,
            clear,
            undo,
            redo,
            remove_mention,
            remove_entity,
            remove_entities,
            set_kept,
            set_kept_many,
            set_person_redaction,
            merge_entities,
            merge_entities_many,
            split_entity,
            edit_entity,
            set_entity_type_many,
            set_entity_role,
            set_entity_color,
            add_wanted_person,
            remove_wanted_person,
            case_wanted,
            add_case_wanted,
            remove_case_wanted,
            move_mention,
            default_ground_truth_path,
            save_ground_truth,
            open_ground_truth,
            set_marking_ground_truth,
            default_output_path,
            export_target,
            export_redacted,
            export_status,
            default_reference_table_path,
            export_reference_table
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
