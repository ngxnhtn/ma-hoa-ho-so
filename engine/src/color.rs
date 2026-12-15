//! Màu che: 5 preset (bộ con Okabe–Ito, phân biệt được với người mù màu
//! thường gặp), không color wheel. Mỗi preset chốt sẵn màu chữ Tên nhãn tương
//! phản ≥ 4.5:1 (WCAG AA) trên nền ô.

use serde::{Deserialize, Serialize};

use crate::EntityType;

/// Màu tô ô che của Thực thể (và Vùng che không gắn Thực thể). Thứ tự khai báo
/// là thứ tự trong bảng chọn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub enum RedactionColor {
    /// Nền đen chữ trắng; mặc định cho mọi Nhãn che trừ Người.
    #[default]
    Black,
    /// Vàng chữ đen; mặc định cho Người.
    Yellow,
    /// Xanh dương chữ trắng.
    Blue,
    /// Đỏ son chữ đen.
    Vermilion,
    /// Xanh lá chữ đen.
    Green,
}

impl RedactionColor {
    pub const ALL: [RedactionColor; 5] =
        [Self::Black, Self::Yellow, Self::Blue, Self::Vermilion, Self::Green];

    /// Màu nền ô (RGB) — hex lấy từ bộ Okabe–Ito.
    pub fn fill(self) -> [u8; 3] {
        match self {
            Self::Black => [0x00, 0x00, 0x00],
            Self::Yellow => [0xF0, 0xE4, 0x42],
            Self::Blue => [0x00, 0x72, 0xB2],
            Self::Vermilion => [0xD5, 0x5E, 0x00],
            Self::Green => [0x00, 0x9E, 0x73],
        }
    }

    /// Màu chữ Tên nhãn trên nền [`fill`](Self::fill): đen hoặc trắng, chốt sẵn
    /// để tương phản luôn ≥ 4.5:1.
    pub fn text(self) -> [u8; 3] {
        match self {
            Self::Black | Self::Blue => [0xFF, 0xFF, 0xFF],
            Self::Yellow | Self::Vermilion | Self::Green => [0x00, 0x00, 0x00],
        }
    }

    /// Mặc định theo Nhãn che: Người vàng, mọi Nhãn che khác đen.
    pub fn default_for(entity_type: EntityType) -> Self {
        if entity_type == EntityType::Person { Self::Yellow } else { Self::Black }
    }
}
