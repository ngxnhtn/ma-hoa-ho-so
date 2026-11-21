//! Font nhúng: Noto Sans Bold (SIL OFL 1.1, xem `assets/fonts/OFL.txt`), dùng
//! để vẽ Nhãn và làm font của lớp chữ ẩn.

use std::sync::LazyLock;

use ab_glyph::{Font, FontRef, GlyphId};

pub(crate) static FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/NotoSans-Bold.ttf");
pub(crate) const FONT_NAME: &[u8] = b"NotoSans-Bold";

pub(crate) static FONT: LazyLock<FontRef<'static>> =
    LazyLock::new(|| FontRef::try_from_slice(FONT_BYTES).expect("font nhúng hợp lệ"));

/// Chiều rộng (đơn vị 1/1000 em) của một ký tự.
pub(crate) fn advance_milli_em(id: GlyphId) -> f32 {
    FONT.h_advance_unscaled(id) * 1000.0 / FONT.units_per_em().unwrap_or(1000.0)
}
