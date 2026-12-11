//! Fixture: tự sinh một Tài liệu giả lập cấu trúc PDF dạng MRC của máy scan
//! (ảnh nền JPEG phủ toàn trang + mask chữ 1-bit vẽ đè lên) cùng một annotation
//! có hình hiển thị (như dấu đóng thêm bằng phần mềm), vì dữ liệu thật không
//! được commit.

#![allow(dead_code)]

pub mod drawing;

use engine::{Engine, Rect, RedactionRegion};
use image::{ImageEncoder, Rgb, RgbImage};
use pdf_writer::types::AnnotationType;
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect as PdfRect, Ref, TextStr};

/// Trang 200×100pt. Ảnh nền 834×417px ⇒ ~300dpi.
pub const PAGE_W_PT: f32 = 200.0;
pub const PAGE_H_PT: f32 = 100.0;
pub const BG_W_PX: u32 = 834;
pub const BG_H_PX: u32 = 417;

/// Một vùng trên trang `(x, y, rộng, cao)`, điểm PDF, gốc trên-trái.
pub type Area = (f32, f32, f32, f32);

/// Vùng "chữ" trong mask.
pub const INK: Area = (20.0, 30.0, 60.0, 20.0);
/// Vùng giấy trắng, không có gì.
pub const BLANK: Area = (120.0, 30.0, 60.0, 20.0);
/// Vùng annotation tô đen (hình hiển thị của annotation, không nằm trong nội dung trang).
pub const STAMP: Area = (150.0, 65.0, 40.0, 25.0);

pub fn region(page: usize, (x, y, width, height): Area) -> RedactionRegion {
    RedactionRegion { page, rect: Rect { x, y, width, height } }
}

/// Chuỗi metadata của file gốc; không được xuất hiện trong Bản đã che.
pub const SOURCE_CREATOR: &str = "Canon iR-ADV SECRET-SCANNER";

pub fn engine() -> Engine {
    Engine::new(&engine::locate(engine::Bundled::Pdfium, None)).expect("không nạp được PDFium; chạy scripts/fetch-pdfium.sh")
}

/// Sinh PDF MRC giả lập với `pages` trang giống nhau.
pub fn mrc_pdf(pages: usize) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let catalog = Ref::new(1);
    let tree = Ref::new(2);
    let info = Ref::new(3);
    let mut next = 4;
    let mut alloc = || {
        let r = Ref::new(next);
        next += 1;
        r
    };

    let bg_jpeg = background_jpeg();
    let (mask_w, mask_h, mask_bits) = ink_mask();

    let mut page_ids = Vec::new();
    for _ in 0..pages {
        let page = alloc();
        let content = alloc();
        let bg = alloc();
        let mask = alloc();
        let annot = alloc();
        let annot_ap = alloc();
        page_ids.push(page);

        let mut p = pdf.page(page);
        p.parent(tree)
            .media_box(PdfRect::new(0.0, 0.0, PAGE_W_PT, PAGE_H_PT))
            .contents(content)
            .annotations([annot]);
        p.resources()
            .x_objects()
            .pair(Name(b"Bg"), bg)
            .pair(Name(b"M0"), mask);
        p.finish();

        let mut img = pdf.image_xobject(bg, &bg_jpeg);
        img.width(BG_W_PX as i32).height(BG_H_PX as i32);
        img.color_space().device_rgb();
        img.bits_per_component(8);
        img.filter(Filter::DctDecode);
        img.finish();

        let mut m = pdf.image_xobject(mask, &mask_bits);
        m.width(mask_w as i32).height(mask_h as i32).image_mask(true);
        m.bits_per_component(1);
        m.finish();

        let (x, y, w, h) = INK;
        let mut c = Content::new();
        c.save_state();
        c.transform([PAGE_W_PT, 0.0, 0.0, PAGE_H_PT, 0.0, 0.0]);
        c.x_object(Name(b"Bg"));
        c.restore_state();
        c.save_state();
        c.set_fill_rgb(0.0, 0.0, 0.0);
        // PDF có gốc dưới-trái.
        c.transform([w, 0.0, 0.0, h, x, PAGE_H_PT - y - h]);
        c.x_object(Name(b"M0"));
        c.restore_state();
        pdf.stream(content, &c.finish());

        let (sx, sy, sw, sh) = STAMP;
        let rect = PdfRect::new(sx, PAGE_H_PT - sy - sh, sx + sw, PAGE_H_PT - sy);
        let mut a = pdf.annotation(annot);
        a.subtype(AnnotationType::Square).rect(rect);
        a.appearance().normal().stream(annot_ap);
        a.finish();
        let mut ap = Content::new();
        ap.set_fill_rgb(0.0, 0.0, 0.0);
        ap.rect(0.0, 0.0, sw, sh);
        ap.fill_nonzero();
        let ap = ap.finish();
        pdf.form_xobject(annot_ap, &ap).bbox(PdfRect::new(0.0, 0.0, sw, sh));
    }

    pdf.pages(tree).kids(page_ids.iter().copied()).count(pages as i32);
    pdf.catalog(catalog).pages(tree);
    pdf.document_info(info).creator(TextStr(SOURCE_CREATOR));
    pdf.finish()
}

fn background_jpeg() -> Vec<u8> {
    // Nền trắng ngà như giấy scan.
    let img = RgbImage::from_pixel(BG_W_PX, BG_H_PX, Rgb([250, 248, 240]));
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90)
        .write_image(img.as_raw(), BG_W_PX, BG_H_PX, image::ExtendedColorType::Rgb8)
        .unwrap();
    out
}

/// Mask 1-bit đặc (toàn bit 0 = vẽ, theo Decode mặc định của ImageMask).
fn ink_mask() -> (u32, u32, Vec<u8>) {
    let (w, h) = (250u32, 84u32);
    let row_bytes = w.div_ceil(8) as usize;
    (w, h, vec![0u8; row_bytes * h as usize])
}

/// Độ sáng trung bình của vùng trên ảnh dựng ở `dpi` (bỏ 2px mép).
pub fn mean_luma(img: &RgbImage, dpi: f32, area: Area) -> f32 {
    let lumas: Vec<f32> = lumas(img, dpi, area).collect();
    lumas.iter().sum::<f32>() / lumas.len() as f32
}

/// Độ sáng lớn nhất của vùng (bỏ 2px mép): pixel sáng nhất cũng phải tối.
pub fn max_luma(img: &RgbImage, dpi: f32, area: Area) -> f32 {
    lumas(img, dpi, area).fold(0.0, f32::max)
}

fn lumas(img: &RgbImage, dpi: f32, (x, y, w, h): Area) -> impl Iterator<Item = f32> + '_ {
    let s = dpi / 72.0;
    let (x0, y0) = ((x * s).ceil() as u32 + 2, (y * s).ceil() as u32 + 2);
    let (x1, y1) = (((x + w) * s).floor() as u32 - 2, ((y + h) * s).floor() as u32 - 2);
    (y0..y1).flat_map(move |py| {
        (x0..x1).map(move |px| {
            let p = img.get_pixel(px, py).0;
            (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0
        })
    })
}

// ---------------------------------------------------------------------------
// Fixture chữ: vẽ các dòng chữ tiếng Việt bằng Noto Sans để OCR đọc lại.

pub const TEXT_DPI: f32 = 300.0;
const TEXT_SIZE_PT: f32 = 14.0;
const TEXT_LEFT_PT: f32 = 36.0;
const TEXT_TOP_PT: f32 = 40.0;
const TEXT_LINE_PT: f32 = 26.0;

/// Một từ đã vẽ: chữ, khung mực (điểm PDF) và số dòng.
pub struct DrawnWord {
    pub text: String,
    pub ink: Rect,
    pub line: u32,
}

pub struct TextFixture {
    pub image: image::GrayImage,
    pub width_pt: f32,
    pub height_pt: f32,
    pub words: Vec<DrawnWord>,
}

pub fn text_image(lines: &[&str]) -> TextFixture {
    text_image_wide(lines, 420.0)
}

/// Như [`text_image`], với ảnh rộng `width_pt` (cho dòng dài).
pub fn text_image_wide(lines: &[&str], width_pt: f32) -> TextFixture {
    use ab_glyph::{Font, FontRef, PxScale, ScaleFont};

    let font = FontRef::try_from_slice(include_bytes!("../../assets/fonts/NotoSans-Bold.ttf")).unwrap();
    let s = TEXT_DPI / 72.0;
    let scaled = font.as_scaled(PxScale::from(TEXT_SIZE_PT * s));
    let height_pt = TEXT_TOP_PT + TEXT_LINE_PT * lines.len() as f32 + 20.0;
    let mut image = image::GrayImage::from_pixel((width_pt * s) as u32, (height_pt * s) as u32, image::Luma([255]));
    let mut words = Vec::new();

    for (i, line) in lines.iter().enumerate() {
        let baseline = (TEXT_TOP_PT + TEXT_LINE_PT * i as f32) * s;
        let mut x = TEXT_LEFT_PT * s;
        for word in line.split(' ') {
            let mut ink: Option<Rect> = None;
            for c in word.chars() {
                let id = font.glyph_id(c);
                let glyph = id.with_scale_and_position(scaled.scale(), ab_glyph::point(x, baseline));
                if let Some(outline) = font.outline_glyph(glyph) {
                    let b = outline.px_bounds();
                    outline.draw(|gx, gy, cov| {
                        let (px, py) = (b.min.x as u32 + gx, b.min.y as u32 + gy);
                        let v = (255.0 * (1.0 - cov)) as u8;
                        let p = image.get_pixel_mut(px, py);
                        p.0[0] = p.0[0].min(v);
                    });
                    let r = Rect { x: b.min.x / s, y: b.min.y / s, width: b.width() / s, height: b.height() / s };
                    ink = Some(ink.map_or(r, |k| k.union(&r)));
                }
                x += scaled.h_advance(id);
            }
            x += scaled.h_advance(font.glyph_id(' '));
            words.push(DrawnWord { text: word.to_string(), ink: ink.unwrap(), line: i as u32 });
        }
    }
    TextFixture { image, width_pt, height_pt, words }
}

/// PDF mỗi trang là ảnh xám (không nén) của một `text_image`.
pub fn text_pdf(pages: &[&[&str]]) -> Vec<u8> {
    let fixtures: Vec<TextFixture> = pages.iter().map(|lines| text_image(lines)).collect();
    images_pdf(fixtures.iter().map(|fx| PageImage {
        raw: fx.image.as_raw(),
        width: fx.image.width(),
        height: fx.image.height(),
        size_pt: (fx.width_pt, fx.height_pt),
        rgb: false,
    }))
}

/// Một trang của [`images_pdf`]: ảnh (8 bit, xám hay RGB, không nén) phủ cả trang.
struct PageImage<'a> {
    raw: &'a [u8],
    width: u32,
    height: u32,
    size_pt: (f32, f32),
    rgb: bool,
}

/// PDF mỗi trang là một ảnh phủ cả trang.
fn images_pdf<'a>(pages: impl IntoIterator<Item = PageImage<'a>>) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let (catalog, tree) = (Ref::new(1), Ref::new(2));
    let mut next = 3;
    let mut page_ids = Vec::new();
    for im in pages {
        let (page, content, img) = (Ref::new(next), Ref::new(next + 1), Ref::new(next + 2));
        next += 3;
        page_ids.push(page);
        let (w_pt, h_pt) = im.size_pt;

        let mut p = pdf.page(page);
        p.parent(tree).media_box(PdfRect::new(0.0, 0.0, w_pt, h_pt)).contents(content);
        p.resources().x_objects().pair(Name(b"Im"), img);
        p.finish();

        let mut x = pdf.image_xobject(img, im.raw);
        x.width(im.width as i32).height(im.height as i32);
        if im.rgb {
            x.color_space().device_rgb();
        } else {
            x.color_space().device_gray();
        }
        x.bits_per_component(8);
        x.finish();

        let mut c = Content::new();
        c.transform([w_pt, 0.0, 0.0, h_pt, 0.0, 0.0]);
        c.x_object(Name(b"Im"));
        pdf.stream(content, &c.finish());
    }
    pdf.pages(tree).kids(page_ids.iter().copied()).count(page_ids.len() as i32);
    pdf.catalog(catalog).pages(tree);
    pdf.finish()
}

pub fn tesseract() -> engine::Tesseract {
    use engine::{Bundled, locate};
    engine::Tesseract::new(locate(Bundled::Tesseract, None), locate(Bundled::TessData, None))
}

/// PDF chữ kèm "văn bản OCR" lấy thẳng từ vị trí đã vẽ (không cần Tesseract).
pub fn text_pdf_with_text(pages: &[&[&str]]) -> (Vec<u8>, engine::DocumentText) {
    let text = engine::DocumentText {
        pages: pages
            .iter()
            .map(|lines| {
                let fx = text_image(lines);
                engine::PageText {
                    width_pt: fx.width_pt,
                    height_pt: fx.height_pt,
                    words: fx
                        .words
                        .into_iter()
                        .map(|w| engine::Word { text: w.text, bbox: w.ink, confidence: 95.0, line: w.line })
                        .collect(),
                }
            })
            .collect(),
    };
    (text_pdf(pages), text)
}

/// Kế hoạch xuất chỉ gồm Vùng che vẽ tay.
pub fn plan(regions: &[RedactionRegion]) -> engine::RedactionPlan {
    engine::RedactionPlan::from_regions(regions)
}

// ---------------------------------------------------------------------------
// Văn bản OCR dựng tay và Thực thể, cho test không cần PDF.

pub const EXACT: engine::SearchOptions = engine::SearchOptions { ignore_diacritics: false, ocr_tolerant: false };

/// Mỗi phần tử là một trang 600×800pt; dòng thứ i ở y = 100 + 20i, mỗi ký tự
/// rộng 6pt, cách từ 6pt.
pub fn lines_doc(pages: &[&[&str]]) -> engine::DocumentText {
    let page = |lines: &[&str]| {
        let mut words = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            let mut x = 50.0;
            for w in line.split(' ') {
                let width = 6.0 * w.chars().count() as f32;
                let bbox = Rect { x, y: 100.0 + 20.0 * i as f32, width, height: 12.0 };
                words.push(engine::Word { text: w.to_string(), bbox, confidence: 90.0, line: i as u32 });
                x += width + 6.0;
            }
        }
        engine::PageText { width_pt: 600.0, height_pt: 800.0, words }
    };
    engine::DocumentText { pages: pages.iter().map(|p| page(p)).collect() }
}

/// Tìm khớp chính xác rồi gắn mọi kết quả vào một Thực thể mới.
pub fn add_entity(case: &mut engine::Case, query: &str, entity_type: engine::EntityType) -> engine::EntityId {
    let hits: Vec<_> = case.search(query, EXACT).into_iter().map(|r| r.mention).collect();
    assert!(!hits.is_empty(), "không tìm thấy {query}");
    case.add_mentions(engine::Target::New { entity_type, value: query.into() }, hits).unwrap()
}

/// Đề xuất che các Nhãn che `types` trên Tài liệu duy nhất của Hồ sơ.
pub fn suggest_in_the_document(case: &mut engine::Case, types: &[engine::EntityType]) -> engine::Result<()> {
    let doc = case.documents()[0].id;
    case.suggest_and_propagate(doc, types)
}

/// Nạp PDF (Tài liệu hoặc Bản đã che) để dựng trang, OCR, xuất.
pub fn load(engine: &Engine, pdf: &[u8]) -> engine::Document {
    engine.load(pdf.to_vec()).expect("PDF đọc được")
}

/// PDF một trang là ảnh màu `img` (không nén) dựng ở `dpi`.
pub fn image_pdf(img: &RgbImage, dpi: f32) -> Vec<u8> {
    let size_pt = (img.width() as f32 * 72.0 / dpi, img.height() as f32 * 72.0 / dpi);
    images_pdf([PageImage { raw: img.as_raw(), width: img.width(), height: img.height(), size_pt, rgb: true }])
}

/// Thư mục tạm trống, riêng cho lần chạy test này.
pub fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("hoso-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
