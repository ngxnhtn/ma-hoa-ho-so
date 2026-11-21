//! Nhận diện tự động: đề xuất Thực thể từ văn bản OCR.

use serde::{Deserialize, Serialize};

use crate::{DocumentText, EntityType, Mention};

/// Một Lần nhắc được đề xuất che, kèm Loại thực thể dự đoán.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Suggestion {
    pub entity_type: EntityType,
    pub mention: Mention,
}

/// Đề xuất các Lần nhắc cần che. Chưa có luật nào: ticket 04 thêm nhận diện
/// theo cấu trúc bản án, cáo trạng.
pub fn suggest(_text: &DocumentText) -> Vec<Suggestion> {
    Vec::new()
}
