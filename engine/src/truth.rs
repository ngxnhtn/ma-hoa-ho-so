//! Dữ liệu chuẩn của một Tài liệu: mọi Thực thể cần che và mọi Lần nhắc của
//! chúng, do người dùng đánh dấu. Dùng để đo nhận diện tự động.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{EntityType, Mention};

/// Nơi lưu dữ liệu chuẩn của Tài liệu: `<tên gốc>.truth.json`, cùng thư mục.
pub fn ground_truth_path(document: &Path) -> PathBuf {
    let stem = document.file_stem().unwrap_or_default().to_string_lossy();
    document.with_file_name(format!("{stem}.truth.json"))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroundTruth {
    /// Tên file của Tài liệu.
    pub document: String,
    pub entities: Vec<TruthEntity>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TruthEntity {
    pub entity_type: EntityType,
    /// Giá trị gốc.
    pub value: String,
    /// Vùng che của mỗi Lần nhắc là chuẩn; các đoạn ký tự OCR (nếu có) chỉ
    /// để mở lại và sửa trong app.
    pub mentions: Vec<Mention>,
}
