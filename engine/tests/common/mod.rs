//! Fixture: tự sinh một Tài liệu giả lập cấu trúc PDF dạng MRC của máy scan
//! (ảnh nền JPEG phủ toàn trang + mask chữ 1-bit vẽ đè lên) cùng một annotation
//! có hình hiển thị (như dấu đóng thêm bằng phần mềm), vì dữ liệu thật không
//! được commit.

#![allow(dead_code)]

use std::path::PathBuf;

use engine::Engine;
use image::{ImageEncoder, Rgb, RgbImage};
use pdf_writer::types::AnnotationType;
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, TextStr};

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

/// Chuỗi metadata của file gốc; không được xuất hiện trong Bản đã che.
pub const SOURCE_CREATOR: &str = "Canon iR-ADV SECRET-SCANNER";

pub fn engine() -> Engine {
    let dir = std::env::var("PDFIUM_LIB_DIR").map(PathBuf::from).unwrap_or_else(|_| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vendor/pdfium/lib")
    });
    Engine::new(&dir).expect("không nạp được PDFium; chạy scripts/fetch-pdfium.sh")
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
            .media_box(Rect::new(0.0, 0.0, PAGE_W_PT, PAGE_H_PT))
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
        let rect = Rect::new(sx, PAGE_H_PT - sy - sh, sx + sw, PAGE_H_PT - sy);
        let mut a = pdf.annotation(annot);
        a.subtype(AnnotationType::Square).rect(rect);
        a.appearance().normal().stream(annot_ap);
        a.finish();
        let mut ap = Content::new();
        ap.set_fill_rgb(0.0, 0.0, 0.0);
        ap.rect(0.0, 0.0, sw, sh);
        ap.fill_nonzero();
        let ap = ap.finish();
        pdf.form_xobject(annot_ap, &ap).bbox(Rect::new(0.0, 0.0, sw, sh));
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
