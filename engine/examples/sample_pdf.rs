//! Sinh một Tài liệu PDF scan giả để thử app (không dùng dữ liệu thật): mỗi
//! trang A4 là một ảnh xám 300 dpi nén JPEG, chữ tiếng Việt với tên, địa chỉ
//! bịa ra.
//!
//! `cargo run --release -p engine --example sample_pdf -- <số trang> <file ra>`

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::{GrayImage, Luma};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref};

const DPI: f32 = 300.0;
const A4: (f32, f32) = (595.0, 842.0);
const LINES: &[&str] = &[
    "TÒA ÁN NHÂN DÂN KHU VỰC 3 - TỈNH AN BÌNH",
    "BẢN ÁN HÌNH SỰ SƠ THẨM SỐ 12/2025/HS-ST",
    "Bị cáo Trần Văn Bình, sinh năm 1990; nơi cư trú: thôn Phú Xuân,",
    "xã An Hòa, tỉnh An Bình; con ông Trần Văn Cường và bà Lê Thị Hoa.",
    "Bị hại: ông Phạm Quốc Dũng, sinh năm 1985, trú tại thôn Đông.",
    "Khoảng 21 giờ ngày 10/01/2025, Trần Văn Bình đi bộ đến nhà ông",
    "Phạm Quốc Dũng, thấy cửa không khóa nên lẻn vào lấy điện thoại.",
    "Bình mang điện thoại đi bán được 2.000.000 đồng rồi tiêu xài hết.",
    "Tại phiên tòa, bị cáo Bình thành khẩn khai nhận hành vi phạm tội.",
    "Bà Lê Thị Hoa có đơn xin giảm nhẹ hình phạt cho bị cáo.",
];

fn page_image(font: &FontRef, number: usize) -> GrayImage {
    let s = DPI / 72.0;
    let mut img = GrayImage::from_pixel((A4.0 * s) as u32, (A4.1 * s) as u32, Luma([250]));
    let scaled = font.as_scaled(PxScale::from(11.0 * s));
    let mut lines: Vec<String> = Vec::new();
    while lines.len() < 36 {
        lines.extend(LINES.iter().map(|l| l.to_string()));
    }
    lines.truncate(36);
    lines.push(format!("Trang {number}"));
    for (i, line) in lines.iter().enumerate() {
        let baseline = (80.0 + 19.0 * i as f32) * s;
        let mut x = 60.0 * s;
        for c in line.chars() {
            let id = font.glyph_id(c);
            if let Some(outline) = font.outline_glyph(id.with_scale_and_position(scaled.scale(), ab_glyph::point(x, baseline))) {
                let b = outline.px_bounds();
                outline.draw(|gx, gy, cov| {
                    let (px, py) = (b.min.x as u32 + gx, b.min.y as u32 + gy);
                    if px < img.width() && py < img.height() {
                        let p = img.get_pixel_mut(px, py);
                        p.0[0] = p.0[0].min((255.0 * (1.0 - cov)) as u8);
                    }
                });
            }
            x += scaled.h_advance(id);
        }
    }
    img
}

fn main() {
    let mut args = std::env::args().skip(1);
    let pages: usize = args.next().and_then(|n| n.parse().ok()).expect("số trang");
    let out = args.next().expect("file ra");
    let font = FontRef::try_from_slice(include_bytes!("../assets/fonts/NotoSans-Bold.ttf")).unwrap();

    let mut pdf = Pdf::new();
    let (catalog, tree) = (Ref::new(1), Ref::new(2));
    let mut kids = Vec::new();
    for n in 0..pages {
        let (page, content, image) = (Ref::new(3 + 3 * n as i32), Ref::new(4 + 3 * n as i32), Ref::new(5 + 3 * n as i32));
        let img = page_image(&font, n + 1);
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 75).encode_image(&img).unwrap();
        let mut x = pdf.image_xobject(image, &jpeg);
        x.filter(Filter::DctDecode);
        x.width(img.width() as i32);
        x.height(img.height() as i32);
        x.color_space().device_gray();
        x.bits_per_component(8);
        x.finish();
        let mut c = Content::new();
        c.transform([A4.0, 0.0, 0.0, A4.1, 0.0, 0.0]);
        c.x_object(Name(b"Im"));
        pdf.stream(content, &c.finish());
        let mut p = pdf.page(page);
        p.parent(tree).media_box(Rect::new(0.0, 0.0, A4.0, A4.1)).contents(content);
        p.resources().x_objects().pair(Name(b"Im"), image);
        p.finish();
        kids.push(page);
    }
    pdf.pages(tree).kids(kids.iter().copied()).count(pages as i32);
    pdf.catalog(catalog).pages(tree);
    std::fs::write(&out, pdf.finish()).unwrap();
    println!("{pages} trang -> {out}");
}
