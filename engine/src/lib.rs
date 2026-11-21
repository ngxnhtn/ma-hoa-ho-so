//! Engine che thông tin trên Tài liệu PDF scan. Không phụ thuộc Tauri.

use std::path::Path;

use image::RgbImage;
use pdfium_render::prelude::*;

mod output;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("PDFium: {0}")]
    Pdfium(#[from] PdfiumError),
    #[error("Vùng che nằm trên trang {page} nhưng Tài liệu chỉ có {pages} trang")]
    PageOutOfRange { page: usize, pages: usize },
    #[error("không nén được ảnh trang: {0}")]
    Image(#[from] image::ImageError),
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

/// Hình chữ nhật sẽ bị tô đặc trong Bản đã che.
/// Toạ độ tính bằng điểm PDF (1/72 inch), gốc ở góc trên-trái trang.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RedactionRegion {
    /// Chỉ số trang, bắt đầu từ 0.
    pub page: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub struct Engine {
    pdfium: Pdfium,
}

impl Engine {
    /// Nạp thư viện PDFium từ thư mục `lib_dir`.
    pub fn new(lib_dir: &Path) -> Result<Self> {
        let bindings =
            Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(lib_dir))?;
        Ok(Self { pdfium: Pdfium::new(bindings) })
    }

    pub fn pages(&self, pdf: &[u8]) -> Result<Vec<PageInfo>> {
        let doc = self.pdfium.load_pdf_from_byte_slice(pdf, None)?;
        doc.pages().iter().map(|p| page_info(&p)).collect()
    }

    /// Dựng toàn trang (gộp mọi lớp ảnh nền và mask chữ) thành một ảnh RGB.
    pub fn render_page(&self, pdf: &[u8], index: usize, dpi: f32) -> Result<RgbImage> {
        let doc = self.pdfium.load_pdf_from_byte_slice(pdf, None)?;
        let page = doc.pages().get(index as PdfPageIndex)?;
        render(&page, dpi)
    }

    /// Xuất Bản đã che (ADR-0001): mỗi trang được dựng thành một ảnh ở độ phân
    /// giải gốc, tô đặc pixel tại các Vùng che, rồi ghi vào một PDF mới.
    /// Không sao chép object, metadata hay lớp chữ nào từ file gốc.
    pub fn redact(&self, pdf: &[u8], regions: &[RedactionRegion]) -> Result<Vec<u8>> {
        let doc = self.pdfium.load_pdf_from_byte_slice(pdf, None)?;
        let pages = doc.pages();
        let count = pages.len() as usize;
        if let Some(r) = regions.iter().find(|r| r.page >= count) {
            return Err(Error::PageOutOfRange { page: r.page, pages: count });
        }

        let mut out = output::Writer::new();
        for (index, page) in pages.iter().enumerate() {
            let info = page_info(&page)?;
            let dpi = info.native_dpi.min(MAX_EXPORT_DPI);
            let mut img = render(&page, dpi)?;
            let px_per_pt = img.width() as f32 / info.width_pt;
            for r in regions.iter().filter(|r| r.page == index) {
                fill(&mut img, r, px_per_pt);
            }
            out.add_page(&info, &img)?;
        }
        Ok(out.finish())
    }
}

/// Giới hạn để một trang scan bất thường không làm tràn bộ nhớ.
const MAX_EXPORT_DPI: f32 = 600.0;

const REDACTION_FILL: image::Rgb<u8> = image::Rgb([0, 0, 0]);

/// Tô đặc Vùng che; làm tròn ra ngoài để không sót mép chữ.
fn fill(img: &mut RgbImage, r: &RedactionRegion, px_per_pt: f32) {
    let x0 = (r.x * px_per_pt).floor().max(0.0) as u32;
    let y0 = (r.y * px_per_pt).floor().max(0.0) as u32;
    let x1 = (((r.x + r.width) * px_per_pt).ceil() as u32).min(img.width());
    let y1 = (((r.y + r.height) * px_per_pt).ceil() as u32).min(img.height());
    for y in y0..y1 {
        for x in x0..x1 {
            img.put_pixel(x, y, REDACTION_FILL);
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
            let pt = o.bounds().ok()?.width().value;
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

/// Đường dẫn mặc định của Bản đã che: `<tên gốc>_da-che.pdf`, cùng thư mục với Tài liệu.
pub fn redacted_output_path(input: &Path) -> std::path::PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    input.with_file_name(format!("{stem}_da-che.pdf"))
}
