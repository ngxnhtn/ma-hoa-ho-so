//! Tẩy mực đỏ trong Vùng che Con dấu, chữ ký: đổi pixel mực đỏ (kể cả viền
//! chuyển sắc hồng) thành màu giấy ước lượng tại chỗ, để chữ đen bên dưới vẫn
//! đọc được. Cũng dùng để nhận ra từ OCR nằm chủ yếu trên mực đỏ của con dấu.

use image::{Rgb, RgbImage};

use crate::Rect;

/// Kênh đỏ tối thiểu của pixel mực đỏ (mực đỏ rất sẫm trên chữ đen vẫn nhận).
const RED_MIN_CHANNEL: i32 = 45;
/// Độ trội tối thiểu của kênh đỏ so với kênh thấp hơn (phần trăm): nhận cả
/// viền hồng nhạt chuyển sắc giữa mực đỏ và giấy.
const RED_MIN_SHARE_PCT: i32 = 15;
/// Lệch sắc tối đa giữa xanh lá và xanh dương so với độ trội đỏ (phần trăm):
/// giữ mực đỏ/hồng đỏ, loại giấy ngà và mực cam/nâu.
const RED_MAX_HUE_DEV_PCT: i32 = 35;
/// Độ sáng tối thiểu của pixel giấy (0–255).
const PAPER_MIN_LUMA: u32 = 150;
/// Độ sáng tối đa của pixel mực không đỏ (chữ đen) trong khung từ.
const INK_MAX_LUMA: u32 = 170;
/// Mực đen tối đa còn được coi là không đáng kể so với mực đỏ (phần trăm của
/// mực đỏ) khi xét từ OCR có phải chữ của chính con dấu: chữ đen thật dưới dấu
/// luôn còn phần nét đen nhiều hơn mức này.
const RED_WORD_MAX_DARK_PCT: u32 = 20;
/// Vùng ít hơn chừng này pixel giấy thì lấy thêm mẫu quanh vùng.
const MIN_PAPER_SAMPLES: u32 = 32;
/// Mẫu màu giấy mở rộng ra mỗi phía thêm 1/10 cỡ vùng, tối thiểu 16 điểm ảnh.
const PAPER_RING_DIVISOR: u32 = 10;
const PAPER_RING_MIN_PX: u32 = 16;

/// Giới hạn pixel (nửa mở) của một hình chữ nhật trên ảnh.
#[derive(Clone, Copy)]
pub(crate) struct PxBounds {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

impl PxBounds {
    fn pixels(&self) -> impl Iterator<Item = (u32, u32)> {
        (self.y0..self.y1).flat_map(move |y| (self.x0..self.x1).map(move |x| (x, y)))
    }
}

/// Pixel là mực đỏ (để tẩy): kênh đỏ trội, sắc gần đỏ hoặc hồng; nhận cả viền
/// chuyển sắc giữa mực đỏ và giấy. Giấy ngà, mực đen, xanh, xám không thỏa.
pub(crate) fn is_red_ink([r, g, b]: [u8; 3]) -> bool {
    let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
    let delta = r - g.min(b);
    r >= g
        && r >= b
        && r >= RED_MIN_CHANNEL
        && delta * 100 >= RED_MIN_SHARE_PCT * r
        && (g - b).abs() * 100 <= RED_MAX_HUE_DEV_PCT * delta
}

/// Giới hạn pixel của hình chữ nhật `r` (điểm PDF) trên ảnh dựng ở `px_per_pt`
/// điểm ảnh mỗi điểm, làm tròn ra ngoài và cắt theo mép ảnh.
pub(crate) fn pixel_bounds(img: &RgbImage, r: &Rect, px_per_pt: f32) -> PxBounds {
    let clamp = |v: f32, max: u32| v.max(0.0).min(max as f32) as u32;
    let x0 = clamp((r.x * px_per_pt).floor(), img.width());
    let y0 = clamp((r.y * px_per_pt).floor(), img.height());
    let x1 = clamp((r.right() * px_per_pt).ceil(), img.width());
    let y1 = clamp((r.bottom() * px_per_pt).ceil(), img.height());
    PxBounds { x0, y0, x1: x1.max(x0), y1: y1.max(y0) }
}

/// Đổi mọi pixel mực đỏ trong hình chữ nhật `r` (điểm PDF) thành màu giấy ước
/// lượng tại chỗ. Chữ đen bên dưới không phải mực đỏ nên còn nguyên.
pub(crate) fn erase_red_ink(img: &mut RgbImage, r: &Rect, px_per_pt: f32) {
    let bounds = pixel_bounds(img, r, px_per_pt);
    let paper = Rgb(estimate_paper(img, bounds));
    for (x, y) in bounds.pixels() {
        if is_red_ink(img.get_pixel(x, y).0) {
            img.put_pixel(x, y, paper);
        }
    }
}

/// Từ OCR có nằm chủ yếu trên mực đỏ không: mực đỏ chỉ xét trong phần khung
/// từ nằm trong Vùng che Con dấu, chữ ký `clip`; mực đen xét cả khung từ để
/// chữ đen thật của Tài liệu (kể cả thò ra ngoài Vùng) không bị bỏ. Chỉ nhận
/// là chữ của con dấu khi mực đỏ gần như là toàn bộ mực trong khung từ.
pub(crate) fn word_lies_on_red_ink(img: &RgbImage, bbox: &Rect, clip: &Rect, px_per_pt: f32) -> bool {
    let word = pixel_bounds(img, bbox, px_per_pt);
    let seal = pixel_bounds(img, clip, px_per_pt);
    let red_bounds = PxBounds {
        x0: word.x0.max(seal.x0),
        y0: word.y0.max(seal.y0),
        x1: word.x1.min(seal.x1),
        y1: word.y1.min(seal.y1),
    };
    if red_bounds.x0 >= red_bounds.x1 || red_bounds.y0 >= red_bounds.y1 {
        return false;
    }
    let red = red_bounds.pixels().filter(|&(x, y)| is_red_ink(img.get_pixel(x, y).0)).count() as u32;
    let dark = word
        .pixels()
        .filter(|&(x, y)| {
            let p = img.get_pixel(x, y).0;
            !is_red_ink(p) && luma(p) < INK_MAX_LUMA
        })
        .count() as u32;
    red >= 2 && dark * 100 <= RED_WORD_MAX_DARK_PCT * red
}

/// Màu giấy ước lượng tại chỗ: trung vị từng kênh của các pixel sáng không đỏ
/// trong vùng; vùng toàn mực đỏ hay chữ thì lấy thêm một vòng quanh vùng; vẫn
/// không có thì trắng.
fn estimate_paper(img: &RgbImage, bounds: PxBounds) -> [u8; 3] {
    let mut hist = [[0u32; 256]; 3];
    let mut count = sample_paper(img, bounds, &mut hist);
    if count < MIN_PAPER_SAMPLES {
        let margin = ((bounds.x1 - bounds.x0).max(bounds.y1 - bounds.y0) / PAPER_RING_DIVISOR).max(PAPER_RING_MIN_PX);
        let grown = PxBounds {
            x0: bounds.x0.saturating_sub(margin),
            y0: bounds.y0.saturating_sub(margin),
            x1: (bounds.x1 + margin).min(img.width()),
            y1: (bounds.y1 + margin).min(img.height()),
        };
        hist = [[0u32; 256]; 3];
        count = sample_paper(img, grown, &mut hist);
    }
    if count == 0 {
        return [255, 255, 255];
    }
    [median(&hist[0], count), median(&hist[1], count), median(&hist[2], count)]
}

/// Gom màu các pixel sáng không đỏ trong `bounds` vào `hist`, trả về số pixel.
fn sample_paper(img: &RgbImage, bounds: PxBounds, hist: &mut [[u32; 256]; 3]) -> u32 {
    let mut count = 0u32;
    for (x, y) in bounds.pixels() {
        let p = img.get_pixel(x, y).0;
        if !is_red_ink(p) && luma(p) >= PAPER_MIN_LUMA {
            for (h, v) in hist.iter_mut().zip(p) {
                h[v as usize] += 1;
            }
            count += 1;
        }
    }
    count
}

fn median(hist: &[u32; 256], count: u32) -> u8 {
    let target = count.div_ceil(2);
    let mut acc = 0u32;
    for (v, &n) in hist.iter().enumerate() {
        acc += n;
        if acc >= target {
            return v as u8;
        }
    }
    255
}

fn luma([r, g, b]: [u8; 3]) -> u32 {
    (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000
}
