//! Engine che thông tin trên Tài liệu PDF scan. Không phụ thuộc Tauri.

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use image::RgbImage;
use pdfium_render::prelude::*;

mod bundled;
mod case;
mod color;
mod eval;
mod font;
mod jurisdiction;
mod label;
mod ocr;
mod organization;
mod output;
mod plan;
mod red_ink;
mod reference_table;
mod review;
mod search;
mod seal;
pub mod store;
mod suggest;
mod text;
mod truth;
mod verify;
mod vision;

pub use bundled::{Bundled, locate, locate_from};
pub use color::RedactionColor;
pub use case::{
    Case, CaseDocument, DocumentId, EntityId, EntityMatch, EntityType, LabeledEntity, MentionRef, PersonRedaction,
    SearchResult, Target, WantedPerson,
};
pub use eval::{Missed, Misses, Scorecard, TypeScore, misses, score};
pub use ocr::{OcrEngine, Tesseract};
pub use output::{ColorMode, ExportOptions};
pub use plan::{LabeledRegion, RedactionPlan};
pub use reference_table::{ReferenceRow, ReferenceTable, TableFormat, reference_table_path};
pub use review::{ManualRegion, Review, ReviewState, SEAL_LABEL};
pub use search::{Mention, MentionContext, QueryKind, SearchOptions, WordSpan, search};
pub use seal::find_seals;
pub use store::{CaseId, CaseSummary, DocId, ExportInfo, NewCase, NewDocument, ReopenedCase, SCHEMA_VERSION, StoredDocument, Store};
pub use suggest::{Suggestion, suggest};
pub use text::{DocumentText, PageText, Rect, Word, fold};
pub use truth::{GroundTruth, TruthEntity, ground_truth_path};
pub use verify::{Leak, LeakPlace};
pub use vision::AppleVision;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("PDFium: {0}")]
    Pdfium(#[from] PdfiumError),
    #[error("Vùng che nằm trên trang {page} nhưng Tài liệu chỉ có {pages} trang")]
    PageOutOfRange { page: usize, pages: usize },
    #[error("không nén được ảnh trang: {0}")]
    Image(#[from] image::ImageError),
    #[error("không ghi được file Excel: {0}")]
    Xlsx(#[from] rust_xlsxwriter::XlsxError),
    #[error("không có Thực thể {0:?}")]
    UnknownEntity(EntityId),
    #[error("Lần nhắc không khớp với văn bản OCR của Tài liệu")]
    InvalidMention,
    #[error("OCR: {0}")]
    Ocr(String),
    #[error("đã huỷ")]
    Cancelled,
    #[error("không có Lần nhắc mới: mọi kết quả đã thuộc Thực thể khác")]
    NothingToAdd,
    #[error("Tên nhãn \"{0}\" đã được dùng cho Thực thể khác")]
    DuplicateLabel(String),
    #[error("dữ liệu chuẩn không hợp lệ: {0}")]
    InvalidGroundTruth(String),
    #[error("dữ liệu chuẩn theo Nhãn che cũ ({0}), cần làm lại theo Nhãn che mới")]
    OldGroundTruth(String),
    #[error("chưa có văn bản OCR (OCR chưa xong hoặc đã thất bại)")]
    NoOcrText,
    #[error("không có Vùng che vẽ tay {0:?}")]
    UnknownRegion(String),
    #[error("Hồ sơ đã có Thực thể: Hoàn tác hoặc xoá hết Thực thể trước khi đánh dấu Dữ liệu chuẩn")]
    CaseHasEntities,
    #[error("đang đánh dấu Dữ liệu chuẩn: không Đề xuất")]
    MarkingGroundTruth,
    #[error("không có Tài liệu {0:?} trong Hồ sơ")]
    UnknownDocument(DocumentId),
    #[error("Tài liệu đã có văn bản OCR")]
    DocumentHasText,
    #[error("Tài liệu có {expected} trang nhưng văn bản OCR có {got} trang")]
    PageCountMismatch { expected: usize, got: usize },
    #[error("Dữ liệu chuẩn chỉ dùng được trong Hồ sơ có đúng một Tài liệu")]
    GroundTruthNeedsOneDocument,
    #[error("kho Hồ sơ: {0}")]
    Store(String),
    #[error("Vai trò chỉ gán được cho Người")]
    NotPerson,
    #[error("không gộp được Thực thể Giữ lại với Thực thể đang che")]
    MixedKept,
    #[error("tên người chờ không được để trống")]
    EmptyWanted,
    #[error("đã có người chờ {0}")]
    DuplicateWanted(String),
    #[error("không có người chờ {0}")]
    UnknownWanted(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Thông tin một trang của Tài liệu.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct PageInfo {
    pub width_pt: f32,
    pub height_pt: f32,
    /// Độ phân giải của ảnh scan trên trang (dpi), dùng để xuất không mất chi tiết.
    pub native_dpi: f32,
}

/// Hình chữ nhật trên ảnh trang sẽ bị tô đặc trong Bản đã che; riêng Vùng che
/// Con dấu, chữ ký thì tẩy mực đỏ thành màu giấy.
/// JSON phẳng: `{page, x, y, width, height}`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RedactionRegion {
    /// Chỉ số trang, bắt đầu từ 0.
    pub page: usize,
    #[serde(flatten)]
    pub rect: Rect,
}

/// Một Tài liệu PDF đã nạp: nội dung file và thông tin các trang, đọc một lần
/// khi nạp. Khi kiểm tra Rò rỉ, Bản đã che cũng được nạp như một Tài liệu mới
/// để dựng lại và OCR lại.
#[derive(Debug, Clone)]
pub struct Document {
    bytes: Vec<u8>,
    pages: Vec<PageInfo>,
}

impl Document {
    pub fn pages(&self) -> &[PageInfo] {
        &self.pages
    }
}

pub struct Engine {
    pdfium: Pdfium,
}

impl Engine {
    /// Nạp thư viện PDFium từ thư mục `lib_dir`. PDFium chỉ nạp được một lần
    /// mỗi tiến trình: Engine tạo sau dùng lại bản đã nạp (bỏ qua `lib_dir`).
    pub fn new(lib_dir: &Path) -> Result<Self> {
        let pdfium =
            match Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(lib_dir)) {
                Ok(bindings) => Pdfium::new(bindings),
                // Đã nạp rồi thì `default()` không nạp lại mà dùng bản đã nạp.
                Err(PdfiumError::PdfiumLibraryBindingsAlreadyInitialized) => Pdfium::default(),
                Err(error) => return Err(error.into()),
            };
        Ok(Self { pdfium })
    }

    /// Nạp nội dung một file PDF; lỗi ngay nếu PDFium không đọc được.
    pub fn load(&self, bytes: Vec<u8>) -> Result<Document> {
        let pages = {
            let doc = self.pdfium.load_pdf_from_byte_slice(&bytes, None)?;
            doc.pages().iter().map(|p| page_info(&p)).collect::<Result<_>>()?
        };
        Ok(Document { bytes, pages })
    }

    /// Dựng toàn trang (gộp mọi lớp ảnh nền và mask chữ) thành một ảnh RGB.
    pub fn render_page(&self, document: &Document, index: usize, dpi: f32) -> Result<RgbImage> {
        let doc = self.pdfium.load_pdf_from_byte_slice(&document.bytes, None)?;
        let page = doc.pages().get(index as PdfPageIndex)?;
        render(&page, dpi)
    }

    /// Đề xuất con dấu: Vùng che của các con dấu đỏ trên mọi trang (xem
    /// [`find_seals`]), theo trang rồi từ trên xuống. Trang được dựng ở
    /// [`SEAL_DPI`], đủ thấy vòng dấu mà nhanh.
    pub fn find_seals_in(&self, document: &Document) -> Result<Vec<RedactionRegion>> {
        let mut out = Vec::new();
        for page in 0..document.pages().len() {
            let img = self.render_page(document, page, SEAL_DPI)?;
            out.extend(find_seals(&img, SEAL_DPI).into_iter().map(|rect| RedactionRegion { page, rect }));
        }
        Ok(out)
    }

    /// Trang `index` dựng thành ảnh JPEG để hiển thị khi Duyệt (nén nhanh và
    /// nhẹ hơn PNG nhiều). Nén ngay trong engine: engine được tối ưu cả ở bản
    /// dev của app, nên lật trang không phải chờ nén.
    pub fn render_page_jpeg(&self, document: &Document, index: usize, dpi: f32) -> Result<Vec<u8>> {
        let img = self.render_page(document, index, dpi)?;
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, VIEW_JPEG_QUALITY).encode_image(&img)?;
        Ok(jpeg)
    }

    /// OCR mọi trang. Trang được dựng lần lượt (PDFium không chạy song song)
    /// rồi OCR song song; `progress(xong, tổng)` được gọi sau mỗi trang. Đặt
    /// `cancel` thành `true` để dừng sớm (trả về [`Error::Cancelled`]).
    pub fn ocr_document(
        &self,
        document: &Document,
        ocr: &dyn OcrEngine,
        progress: &(dyn Fn(usize, usize) + Sync),
        cancel: &AtomicBool,
    ) -> Result<DocumentText> {
        let doc = self.pdfium.load_pdf_from_byte_slice(&document.bytes, None)?;
        let pages: Vec<PdfPage> = doc.pages().iter().collect();
        let total = pages.len();
        let sizes: Vec<PageInfo> = pages.iter().map(page_info).collect::<Result<_>>()?;
        let workers = std::thread::available_parallelism().map_or(2, |n| n.get()).min(total).max(1);

        let results: Mutex<Vec<Option<Result<Vec<Word>>>>> = Mutex::new((0..total).map(|_| None).collect());
        let done = AtomicUsize::new(0);
        let (tx, rx) = std::sync::mpsc::sync_channel::<(usize, image::GrayImage)>(workers);
        let rx = Mutex::new(rx);

        let render_result = std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| {
                    loop {
                        let job = rx.lock().unwrap().recv();
                        let Ok((index, img)) = job else { break };
                        if cancel.load(Ordering::SeqCst) {
                            continue;
                        }
                        let words = ocr.recognize(&img, OCR_DPI);
                        results.lock().unwrap()[index] = Some(words);
                        progress(done.fetch_add(1, Ordering::SeqCst) + 1, total);
                    }
                });
            }
            let rendered = pages.iter().enumerate().try_for_each(|(i, page)| {
                if cancel.load(Ordering::SeqCst) {
                    return Err(Error::Cancelled);
                }
                let img = image::imageops::grayscale(&render(page, OCR_DPI)?);
                // Thợ OCR đã dừng chỉ khi có lỗi; lỗi đó được báo bên dưới.
                let _ = tx.send((i, img));
                Ok::<_, Error>(())
            });
            drop(tx);
            rendered
        });
        render_result?;
        if cancel.load(Ordering::SeqCst) {
            return Err(Error::Cancelled);
        }

        let words = results.into_inner().unwrap();
        let pages = words
            .into_iter()
            .zip(sizes)
            .map(|(w, info)| {
                Ok(PageText {
                    width_pt: info.width_pt,
                    height_pt: info.height_pt,
                    words: w.expect("mọi trang đã được OCR")?,
                })
            })
            .collect::<Result<_>>()?;
        Ok(DocumentText { pages })
    }

    /// Xuất Bản đã che (ADR-0001): mỗi trang được dựng thành một ảnh ở độ phân
    /// giải gốc, tô đặc pixel tại các Vùng che (riêng Vùng che Con dấu, chữ ký
    /// thì tẩy mực đỏ thành màu giấy), vẽ Nhãn, rồi ghi vào một PDF mới cùng
    /// lớp chữ ẩn của kế hoạch. Không sao chép object, metadata hay lớp chữ nào
    /// từ file gốc.
    pub fn redact(&self, document: &Document, plan: &RedactionPlan) -> Result<Vec<u8>> {
        self.redact_with_options(document, plan, &ExportOptions::default(), &|_, _| {})
    }

    /// Như [`Engine::redact`], ghi ảnh trang theo `options` và gọi
    /// `progress(xong, tổng)` sau mỗi trang.
    pub fn redact_with_options(
        &self,
        document: &Document,
        plan: &RedactionPlan,
        options: &ExportOptions,
        progress: &dyn Fn(usize, usize),
    ) -> Result<Vec<u8>> {
        let doc = self.pdfium.load_pdf_from_byte_slice(&document.bytes, None)?;
        let pages = doc.pages();
        let count = pages.len() as usize;
        if let Some(r) = plan.regions.iter().find(|r| r.region.page >= count) {
            return Err(Error::PageOutOfRange { page: r.region.page, pages: count });
        }

        let mut out = output::Writer::new();
        for (index, page) in pages.iter().enumerate() {
            let info = page_info(&page)?;
            let dpi = options.max_dpi.map_or(info.native_dpi, |m| m.min(info.native_dpi)).min(MAX_EXPORT_DPI);
            let mut img = render(&page, dpi)?;
            let px_per_pt = img.width() as f32 / info.width_pt;
            let on_page: Vec<&LabeledRegion> =
                plan.regions.iter().filter(|r| r.region.page == index).collect();
            let (seals, solids): (Vec<_>, Vec<_>) = on_page.into_iter().partition(|r| r.is_seal());
            let source_words =
                plan.text.as_ref().and_then(|t| t.pages.get(index)).map_or(&[][..], |p| &p.words[..]);
            // Chữ của chính con dấu (OCR đọc được trên mực đỏ) thôi không nằm
            // trong lớp chữ ẩn; chữ đen của Tài liệu bên dưới vẫn còn.
            let words: Vec<Word> = if seals.is_empty() {
                source_words.to_vec()
            } else {
                source_words
                    .iter()
                    .filter(|w| {
                        !seals.iter().any(|r| {
                            w.is_under(&r.region.rect)
                                && red_ink::word_lies_on_red_ink(&img, &w.bbox, &r.region.rect, px_per_pt)
                        })
                    })
                    .cloned()
                    .collect()
            };
            for r in &seals {
                red_ink::erase_red_ink(&mut img, &r.region.rect, px_per_pt);
            }
            for r in &solids {
                fill(&mut img, &r.region.rect, px_per_pt, r.color.fill());
            }
            for r in &solids {
                if let Some(text) = &r.label {
                    label::draw(&mut img, &r.region.rect.scaled(px_per_pt), text, px_per_pt, r.color.text());
                }
            }
            out.add_page(&info, &img, &words, options)?;
            progress(index + 1, count);
        }
        Ok(out.finish())
    }

    /// Chữ mà trình đọc PDF copy được từ một trang.
    pub fn page_text(&self, document: &Document, index: usize) -> Result<String> {
        let doc = self.pdfium.load_pdf_from_byte_slice(&document.bytes, None)?;
        let page = doc.pages().get(index as PdfPageIndex)?;
        Ok(page.text()?.all())
    }
}

/// Độ phân giải ảnh trang dùng để tìm con dấu.
pub const SEAL_DPI: f32 = 100.0;

/// Độ phân giải ảnh đưa vào OCR; Tesseract đọc tốt nhất quanh 300dpi.
const OCR_DPI: f32 = 300.0;

/// Giới hạn để một trang scan bất thường không làm tràn bộ nhớ.
const MAX_EXPORT_DPI: f32 = 600.0;

/// Tô đặc Vùng che bằng màu `color`; làm tròn ra ngoài để không sót mép chữ.
fn fill(img: &mut RgbImage, r: &Rect, px_per_pt: f32, color: [u8; 3]) {
    let bounds = red_ink::pixel_bounds(img, r, px_per_pt);
    let fill = image::Rgb(color);
    for y in bounds.y0..bounds.y1 {
        for x in bounds.x0..bounds.x1 {
            img.put_pixel(x, y, fill);
        }
    }
}

fn page_info(page: &PdfPage) -> Result<PageInfo> {
    let width_pt = page.width().value;
    let native_dpi = page
        .objects()
        .iter()
        .filter_map(|o| {
            let img = o.as_image_object()?;
            let px = img.width().ok()? as f32;
            // Chiều rộng ảnh trên trang, đo theo ma trận của ảnh (không theo khung
            // bao), để đúng cả khi ảnh scan được đặt xoay.
            let m = img.matrix().ok()?;
            let pt = m.a().hypot(m.b());
            (pt > 0.0).then(|| px / pt * 72.0)
        })
        .fold(0.0f32, f32::max);
    Ok(PageInfo {
        width_pt,
        height_pt: page.height().value,
        native_dpi: if native_dpi > 0.0 { native_dpi } else { DEFAULT_DPI },
    })
}

const DEFAULT_DPI: f32 = 300.0;

fn render(page: &PdfPage, dpi: f32) -> Result<RgbImage> {
    let w = (page.width().value * dpi / 72.0).round() as i32;
    let h = (page.height().value * dpi / 72.0).round() as i32;
    // Dựng đúng như người xem thấy (kể cả annotation, form): thứ được Duyệt
    // trên màn hình cũng là thứ được xuất, không có gì "ẩn" lọt qua.
    let config = PdfRenderConfig::new()
        .set_target_width(w)
        .set_maximum_height(h)
        .render_form_data(true)
        .render_annotations(true);
    Ok(page.render_with_config(&config)?.as_image()?.into_rgb8())
}

/// Chất lượng JPEG của ảnh trang khi Duyệt (Bản đã che có cách nén riêng).
const VIEW_JPEG_QUALITY: u8 = 85;

const REDACTED_SUFFIX: &str = "_da-che.pdf";

/// File đi kèm Tài liệu, cùng thư mục: `<tên gốc><suffix>`.
pub fn document_sibling(document: &Path, suffix: &str) -> std::path::PathBuf {
    let stem = document.file_stem().unwrap_or_default().to_string_lossy();
    document.with_file_name(format!("{stem}{suffix}"))
}

/// Đường dẫn mặc định của Bản đã che: `<tên gốc>_da-che.pdf`, cùng thư mục với Tài liệu.
pub fn redacted_output_path(input: &Path) -> std::path::PathBuf {
    document_sibling(input, REDACTED_SUFFIX)
}

/// File là Bản đã che (theo tên), không phải Tài liệu gốc.
pub fn is_redacted_output(path: &Path) -> bool {
    path.file_name().is_some_and(|n| n.to_string_lossy().ends_with(REDACTED_SUFFIX))
}
