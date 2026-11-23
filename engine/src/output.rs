//! Ghi Bản đã che: PDF mới, mỗi trang đúng một ảnh phủ kín trang (JPEG màu hoặc
//! xám, hoặc 1-bit nén Flate, theo [`ExportOptions`]), cùng lớp chữ ẩn (chế độ
//! vẽ 3: không hiển thị) để tìm kiếm và copy được. Lớp chữ và font nén Flate.
//!
//! Lớp chữ dùng font Noto Sans nhúng dạng CID (Identity-H, mã = glyph id) kèm
//! bảng ToUnicode, nên chữ tiếng Việt copy ra đúng.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use ab_glyph::Font;
use image::{ExtendedColorType, ImageEncoder, RgbImage};
use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str};

use crate::font::{FONT, FONT_BYTES, FONT_NAME, advance_milli_em};
use crate::{PageInfo, Result, Word};

const CATALOG: Ref = Ref::new(1);
const PAGE_TREE: Ref = Ref::new(2);

/// Cách ghi ảnh trang của Bản đã che.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExportOptions {
    pub color: ColorMode,
    /// Độ phân giải tối đa (dpi) của ảnh trang; `None`: độ phân giải gốc.
    /// Không bao giờ phóng to quá ảnh scan.
    pub max_dpi: Option<f32>,
    /// Chất lượng JPEG (1–100) của ảnh Màu và Xám.
    pub jpeg_quality: u8,
}

impl Default for ExportOptions {
    /// Giữ nguyên: ảnh màu, độ phân giải gốc, JPEG 85.
    fn default() -> Self {
        Self { color: ColorMode::Color, max_dpi: None, jpeg_quality: 85 }
    }
}

/// Kiểu màu của ảnh trang.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ColorMode {
    Color,
    Gray,
    /// Ảnh 1-bit nén Flate: nhẹ nhất; dấu mộc, chữ ký nhạt có thể thành mảng đen hoặc mất.
    BlackWhite,
}

/// Pixel xám tối hơn ngưỡng này là đen khi xuất Đen trắng.
const BLACK_BELOW: u8 = 160;

/// Nén Flate (zlib) cho stream của PDF.
fn flate(data: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(data, 9)
}

/// Font nhúng đã nén: nén một lần, dùng cho mọi Bản đã che.
static FONT_FLATE: LazyLock<Vec<u8>> = LazyLock::new(|| flate(FONT_BYTES));

/// Ảnh trang đã nén, sẵn để ghi vào PDF.
struct Encoded {
    data: Vec<u8>,
    gray: bool,
    bits: i32,
    filter: Filter,
}

fn encode(img: &RgbImage, options: &ExportOptions) -> Result<Encoded> {
    let jpeg = |raw: &[u8], color| -> Result<Vec<u8>> {
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, options.jpeg_quality)
            .write_image(raw, img.width(), img.height(), color)?;
        Ok(out)
    };
    Ok(match options.color {
        ColorMode::Color => {
            Encoded { data: jpeg(img.as_raw(), ExtendedColorType::Rgb8)?, gray: false, bits: 8, filter: Filter::DctDecode }
        }
        ColorMode::Gray => {
            let gray = image::imageops::grayscale(img);
            Encoded { data: jpeg(gray.as_raw(), ExtendedColorType::L8)?, gray: true, bits: 8, filter: Filter::DctDecode }
        }
        ColorMode::BlackWhite => {
            let gray = image::imageops::grayscale(img);
            // Mỗi dòng đủ byte; bit 1 là trắng (Decode mặc định của DeviceGray).
            let row = img.width().div_ceil(8) as usize;
            let mut bits = vec![0u8; row * img.height() as usize];
            for (x, y, p) in gray.enumerate_pixels() {
                if p.0[0] >= BLACK_BELOW {
                    bits[y as usize * row + x as usize / 8] |= 0x80 >> (x % 8);
                }
            }
            Encoded { data: flate(&bits), gray: true, bits: 1, filter: Filter::FlateDecode }
        }
    })
}

struct FontRefs {
    type0: Ref,
    cid: Ref,
    descriptor: Ref,
    file: Ref,
    cmap: Ref,
}

pub(crate) struct Writer {
    pdf: Pdf,
    pages: Vec<Ref>,
    next: i32,
    font: Option<FontRefs>,
    /// Glyph đã dùng trong lớp chữ → ký tự Unicode của nó.
    glyphs: BTreeMap<u16, char>,
}

impl Writer {
    pub fn new() -> Self {
        Self { pdf: Pdf::new(), pages: Vec::new(), next: 3, font: None, glyphs: BTreeMap::new() }
    }

    fn alloc(&mut self) -> Ref {
        let r = Ref::new(self.next);
        self.next += 1;
        r
    }

    fn font_ref(&mut self) -> Ref {
        if self.font.is_none() {
            self.font = Some(FontRefs {
                type0: self.alloc(),
                cid: self.alloc(),
                descriptor: self.alloc(),
                file: self.alloc(),
                cmap: self.alloc(),
            });
        }
        self.font.as_ref().unwrap().type0
    }

    pub fn add_page(&mut self, info: &PageInfo, img: &RgbImage, words: &[Word], options: &ExportOptions) -> Result<()> {
        let encoded = encode(img, options)?;

        let (page, content, image) = (self.alloc(), self.alloc(), self.alloc());
        self.pages.push(page);
        let font = (!words.is_empty()).then(|| self.font_ref());

        let (w, h) = (info.width_pt, info.height_pt);
        let mut c = Content::new();
        c.save_state();
        c.transform([w, 0.0, 0.0, h, 0.0, 0.0]);
        c.x_object(Name(b"Im0"));
        c.restore_state();
        if font.is_some() {
            self.write_text(&mut c, words, h);
        }

        let mut p = self.pdf.page(page);
        p.parent(PAGE_TREE).media_box(Rect::new(0.0, 0.0, w, h)).contents(content);
        let mut res = p.resources();
        res.x_objects().pair(Name(b"Im0"), image);
        if let Some(f) = font {
            res.fonts().pair(Name(b"F0"), f);
        }
        res.finish();
        p.finish();

        let mut x = self.pdf.image_xobject(image, &encoded.data);
        x.width(img.width() as i32).height(img.height() as i32);
        if encoded.gray {
            x.color_space().device_gray();
        } else {
            x.color_space().device_rgb();
        }
        x.bits_per_component(encoded.bits);
        x.filter(encoded.filter);
        x.finish();

        self.pdf.stream(content, &flate(&c.finish())).filter(Filter::FlateDecode);
        Ok(())
    }

    /// Mỗi từ một đoạn chữ ẩn đặt đúng khung của từ, giãn ngang cho khớp bề rộng.
    fn write_text(&mut self, c: &mut Content, words: &[Word], page_height: f32) {
        c.begin_text();
        c.set_text_rendering_mode(pdf_writer::types::TextRenderingMode::Invisible);
        for w in words {
            let size = w.bbox.height.max(1.0);
            // Dấu cách cuối để trình đọc tách từ khi copy.
            let text = format!("{} ", w.text);
            let mut codes = Vec::with_capacity(text.len() * 2);
            let mut width = 0.0;
            for ch in text.chars() {
                let id = FONT.glyph_id(ch);
                if ch != ' ' {
                    width += advance_milli_em(id) * size / 1000.0;
                }
                self.glyphs.entry(id.0).or_insert(ch);
                codes.extend_from_slice(&id.0.to_be_bytes());
            }
            let scale = if width > 0.0 { w.bbox.width / width * 100.0 } else { 100.0 };
            let baseline = page_height - w.bbox.bottom() + w.bbox.height * 0.15;
            c.set_font(Name(b"F0"), size);
            c.set_horizontal_scaling(scale);
            c.set_text_matrix([1.0, 0.0, 0.0, 1.0, w.bbox.x, baseline]);
            c.show(Str(&codes));
        }
        c.end_text();
    }

    pub fn finish(mut self) -> Vec<u8> {
        if let Some(f) = self.font.take() {
            self.write_font(&f);
        }
        let count = self.pages.len() as i32;
        self.pdf.pages(PAGE_TREE).kids(self.pages.iter().copied()).count(count);
        self.pdf.catalog(CATALOG).pages(PAGE_TREE);
        self.pdf.finish()
    }

    fn write_font(&mut self, f: &FontRefs) {
        let info = SystemInfo { registry: Str(b"Adobe"), ordering: Str(b"Identity"), supplement: 0 };
        let upem = FONT.units_per_em().unwrap_or(1000.0);
        let to_milli = |v: f32| v * 1000.0 / upem;

        self.pdf
            .type0_font(f.type0)
            .base_font(Name(FONT_NAME))
            .encoding_predefined(Name(b"Identity-H"))
            .descendant_font(f.cid)
            .to_unicode(f.cmap);

        let mut cid = self.pdf.cid_font(f.cid);
        cid.subtype(CidFontType::Type2)
            .base_font(Name(FONT_NAME))
            .system_info(info)
            .font_descriptor(f.descriptor)
            .default_width(500.0)
            .cid_to_gid_map_predefined(Name(b"Identity"));
        let mut widths = cid.widths();
        for &gid in self.glyphs.keys() {
            widths.consecutive(gid, [advance_milli_em(ab_glyph::GlyphId(gid))]);
        }
        widths.finish();
        cid.finish();

        let (ascent, descent) = (to_milli(FONT.ascent_unscaled()), to_milli(FONT.descent_unscaled()));
        self.pdf
            .font_descriptor(f.descriptor)
            .name(Name(FONT_NAME))
            .flags(FontFlags::SYMBOLIC)
            .bbox(Rect::new(-1000.0, descent, 2000.0, ascent))
            .italic_angle(0.0)
            .ascent(ascent)
            .descent(descent)
            .cap_height(ascent * 0.7)
            .stem_v(120.0)
            .font_file2(f.file);

        self.pdf
            .stream(f.file, &FONT_FLATE)
            .filter(Filter::FlateDecode)
            .pair(Name(b"Length1"), FONT_BYTES.len() as i32);

        let mut cmap = UnicodeCmap::new(Name(b"Custom"), info);
        for (&gid, &ch) in &self.glyphs {
            cmap.pair(gid, ch);
        }
        self.pdf.cmap(f.cmap, &flate(&cmap.finish())).filter(Filter::FlateDecode);
    }
}
