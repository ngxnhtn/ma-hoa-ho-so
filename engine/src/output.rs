//! Ghi Bản đã che: PDF mới, mỗi trang đúng một ảnh JPEG phủ kín trang, cùng
//! lớp chữ ẩn (chế độ vẽ 3: không hiển thị) để tìm kiếm và copy được.
//!
//! Lớp chữ dùng font Noto Sans nhúng dạng CID (Identity-H, mã = glyph id) kèm
//! bảng ToUnicode, nên chữ tiếng Việt copy ra đúng.

use std::collections::BTreeMap;

use ab_glyph::Font;
use image::{ImageEncoder, RgbImage};
use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str};

use crate::label::{FONT, FONT_BYTES, FONT_NAME, advance_milli_em};
use crate::{PageInfo, Result, Word};

const JPEG_QUALITY: u8 = 85;
const CATALOG: Ref = Ref::new(1);
const PAGE_TREE: Ref = Ref::new(2);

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

    pub fn add_page(&mut self, info: &PageInfo, img: &RgbImage, words: &[Word]) -> Result<()> {
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY).write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgb8,
        )?;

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

        let mut x = self.pdf.image_xobject(image, &jpeg);
        x.width(img.width() as i32).height(img.height() as i32);
        x.color_space().device_rgb();
        x.bits_per_component(8);
        x.filter(Filter::DctDecode);
        x.finish();

        self.pdf.stream(content, &c.finish());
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

        self.pdf.stream(f.file, FONT_BYTES).pair(Name(b"Length1"), FONT_BYTES.len() as i32);

        let mut cmap = UnicodeCmap::new(Name(b"Custom"), info);
        for (&gid, &ch) in &self.glyphs {
            cmap.pair(gid, ch);
        }
        self.pdf.cmap(f.cmap, &cmap.finish());
    }
}
