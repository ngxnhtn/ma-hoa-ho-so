//! Nhãn trên Vùng che: cỡ chữ, nới Vùng che cho vừa Nhãn, vẽ chữ Tên nhãn trên
//! nền ô theo màu chữ chốt sẵn của preset (đen/trắng, tương phản ≥ 4.5:1).

use ab_glyph::{Font, PxScale, ScaleFont, point};
use image::RgbImage;

use crate::Rect;
use crate::font::{FONT, advance_milli_em};

/// Cỡ chữ Nhãn (điểm) mong muốn theo chiều cao ô.
fn preferred_size(box_height: f32) -> f32 {
    (box_height * 0.7).clamp(MIN_SIZE_PT, 11.0)
}

const MIN_SIZE_PT: f32 = 5.0;

/// Cỡ chữ (điểm) để Nhãn vừa ô rộng `box_width`: thu nhỏ trước, tối thiểu 5pt.
fn size_for(box_width: f32, box_height: f32, label: &str) -> f32 {
    let preferred = preferred_size(box_height);
    let natural = text_width(label, preferred) + padding(preferred);
    if natural <= box_width { preferred } else { (preferred * box_width / natural).max(MIN_SIZE_PT) }
}

fn padding(size: f32) -> f32 {
    size * 0.5
}

/// Chiều rộng của chuỗi (điểm) ở cỡ chữ `size`.
fn text_width(text: &str, size: f32) -> f32 {
    text.chars().map(|c| advance_milli_em(FONT.glyph_id(c))).sum::<f32>() * size / 1000.0
}

/// Ô đủ rộng cho Nhãn. Thu nhỏ chữ Nhãn trước; nếu ở cỡ nhỏ nhất vẫn không
/// vừa thì nới đều hai bên, không vượt mép trang.
pub(crate) fn fit(rect: &Rect, label: &str, page_width: f32) -> Rect {
    let size = size_for(rect.width, rect.height, label);
    let need = text_width(label, size) + padding(size);
    if rect.width >= need {
        return *rect;
    }
    let width = need.min(page_width);
    let x = (rect.x - (width - rect.width) / 2.0).clamp(0.0, page_width - width);
    Rect { x, width, ..*rect }
}

/// Vẽ Nhãn bằng màu `color`, căn giữa ô (ô tính bằng pixel của `img`).
pub(crate) fn draw(img: &mut RgbImage, rect: &Rect, label: &str, px_per_pt: f32, color: [u8; 3]) {
    let size_px = size_for(rect.width / px_per_pt, rect.height / px_per_pt, label) * px_per_pt;
    let font = FONT.as_scaled(PxScale::from(size_px));
    let width: f32 = label.chars().map(|c| font.h_advance(font.glyph_id(c))).sum();
    let mut x = rect.x + (rect.width - width) / 2.0;
    let baseline = rect.y + rect.height / 2.0 + (font.ascent() + font.descent()) / 2.0;
    let (x_min, y_min) = (rect.x.max(0.0) as u32, rect.y.max(0.0) as u32);
    let (x_max, y_max) = ((rect.right() as u32).min(img.width()), (rect.bottom() as u32) as u32);
    let x_max = x_max.min(img.width());
    let y_max = y_max.min(img.height());

    for c in label.chars() {
        let id = font.glyph_id(c);
        let glyph = id.with_scale_and_position(font.scale(), point(x, baseline));
        if let Some(outline) = FONT.outline_glyph(glyph) {
            let b = outline.px_bounds();
            outline.draw(|gx, gy, cov| {
                let (px, py) = (b.min.x as i64 + gx as i64, b.min.y as i64 + gy as i64);
                if px < x_min as i64 || py < y_min as i64 || px >= x_max as i64 || py >= y_max as i64 {
                    return;
                }
                let p = img.get_pixel_mut(px as u32, py as u32);
                for (ch, &target) in p.0.iter_mut().zip(&color) {
                    *ch = (*ch as f32 + (f32::from(target) - *ch as f32) * cov.min(1.0)).round().clamp(0.0, 255.0) as u8;
                }
            });
        }
        x += font.h_advance(id);
    }
}
