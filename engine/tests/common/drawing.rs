//! Vẽ con dấu, chữ đỏ giả lập lên ảnh trang A4 ở `DRAW_DPI` (toạ độ cm, gốc
//! trên-trái), để thử tìm con dấu.

use image::{Rgb, RgbImage};

pub const DRAW_DPI: f32 = 100.0;
pub const RED: Rgb<u8> = Rgb([215, 45, 55]);
/// Đỏ hồng nhạt, như dấu trên bản scan hơi phai.
pub const FADED_RED: Rgb<u8> = Rgb([225, 110, 125]);
pub const BLACK: Rgb<u8> = Rgb([30, 30, 30]);
pub const BLUE: Rgb<u8> = Rgb([40, 60, 170]);
pub const GRAY: Rgb<u8> = Rgb([110, 110, 110]);

/// Xăng-ti-mét ra pixel ở `DRAW_DPI`.
pub fn px(cm: f32) -> f32 {
    cm / 2.54 * DRAW_DPI
}

/// Trang A4 trắng ngà.
pub fn page() -> RgbImage {
    RgbImage::from_pixel(px(21.0) as u32, px(29.7) as u32, Rgb([250, 250, 248]))
}

fn dot(img: &mut RgbImage, x: f32, y: f32, color: Rgb<u8>) {
    let (x, y) = (x.round() as i64, y.round() as i64);
    if x >= 0 && y >= 0 && (x as u32) < img.width() && (y as u32) < img.height() {
        img.put_pixel(x as u32, y as u32, color);
    }
}

/// Vòng (bầu dục) tâm (`cx`, `cy`), bán trục `rx`, `ry`, nét dày `thick` (cm).
pub fn ring(img: &mut RgbImage, (cx, cy): (f32, f32), (rx, ry): (f32, f32), thick: f32, color: Rgb<u8>) {
    let steps = 2000;
    for k in 0..steps {
        let a = k as f32 / steps as f32 * std::f32::consts::TAU;
        let mut t = 0.0;
        while t < px(thick) {
            dot(img, px(cx) + (px(rx) - t) * a.cos(), px(cy) + (px(ry) - t) * a.sin(), color);
            t += 0.5;
        }
    }
}

/// Hình chữ nhật đặc (cm).
pub fn bar(img: &mut RgbImage, (x, y): (f32, f32), (w, h): (f32, f32), color: Rgb<u8>) {
    for yy in px(y) as u32..px(y + h) as u32 {
        for xx in px(x) as u32..px(x + w) as u32 {
            dot(img, xx as f32, yy as f32, color);
        }
    }
}

/// Một dòng chữ in (giả bằng các nét đứng): rộng `w`, cao `h` (cm).
pub fn text_line(img: &mut RgbImage, (x, y): (f32, f32), (w, h): (f32, f32), color: Rgb<u8>) {
    let mut at = x;
    while at + 0.12 <= x + w {
        bar(img, (at, y), (0.12, h), color);
        at += 0.25;
    }
}

/// Con dấu tròn: vòng ngoài, vòng trong mảnh, chữ ở giữa.
pub fn round_seal(img: &mut RgbImage, (cx, cy): (f32, f32), diameter: f32, color: Rgb<u8>) {
    let r = diameter / 2.0;
    ring(img, (cx, cy), (r, r), 0.1, color);
    ring(img, (cx, cy), (r - 0.45, r - 0.45), 0.04, color);
    text_line(img, (cx - 1.0, cy - 0.3), (2.0, 0.5), color);
}
