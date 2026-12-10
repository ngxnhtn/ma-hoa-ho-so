//! Dữ liệu chuẩn của một Tài liệu: mọi Thực thể cần che và mọi Lần nhắc của
//! chúng, do người dùng đánh dấu. Dùng để đo nhận diện tự động.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{DocumentText, EntityType, Error, Mention, Rect, Result};

/// Nơi lưu dữ liệu chuẩn của Tài liệu: `<tên gốc>.truth.json`, cùng thư mục.
pub fn ground_truth_path(document: &Path) -> PathBuf {
    crate::document_sibling(document, ".truth.json")
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroundTruth {
    /// Tên file của Tài liệu.
    pub document: String,
    pub entities: Vec<TruthEntity>,
}

impl GroundTruth {
    /// Dữ liệu chuẩn còn Nhãn che đã bỏ (Ngày sinh, Liên lạc, Biển số, Tài
    /// khoản, hay Khác "Số khung"/"Số máy"/"IMEI" nay là Giấy tờ) thì báo
    /// [`Error::OldGroundTruth`]: không tự chuyển, người dùng làm lại.
    pub fn from_json(bytes: &[u8]) -> Result<Self> {
        if let Some(old) = removed_entity_types(bytes) {
            return Err(Error::OldGroundTruth(old));
        }
        serde_json::from_slice(bytes).map_err(|e| Error::InvalidGroundTruth(e.to_string()))
    }

    /// Mọi chữ không được còn lộ trong Bản đã che: giá trị gốc của từng Thực
    /// thể và chữ của từng Lần nhắc (dạng ngắn như "bị cáo T", chỗ OCR đọc sai).
    pub fn values(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let all = self.entities.iter().flat_map(|e| {
            std::iter::once(e.value.as_str()).chain(e.mentions.iter().map(|m| m.text.as_str()))
        });
        for v in all.map(str::trim).filter(|v| !v.is_empty()) {
            if !out.iter().any(|o| o == v) {
                out.push(v.to_string());
            }
        }
        out
    }

    /// Bản để chấm điểm: Vùng che vẽ tay (Lần nhắc không có đoạn ký tự OCR)
    /// được thu về phần giao với các từ OCR nằm dưới nó, vì đề xuất tự động chỉ
    /// có thể che theo từ OCR. Vùng che không có từ nào bên dưới giữ nguyên.
    pub fn clipped_to_words(&self, text: &DocumentText) -> GroundTruth {
        let mut out = self.clone();
        for m in out.entities.iter_mut().flat_map(|e| e.mentions.iter_mut()).filter(|m| m.spans.is_empty()) {
            for r in &mut m.regions {
                let words = text.pages.get(r.page).map_or(&[][..], |p| &p.words[..]);
                let ink: Option<Rect> = words
                    .iter()
                    .filter(|w| w.is_under(&r.rect))
                    .map(|w| w.bbox)
                    .reduce(|a, b| a.union(&b));
                if let Some(clipped) = ink.and_then(|i| i.intersection(&r.rect)) {
                    r.rect = clipped;
                }
            }
        }
        out
    }
}

/// Nhãn che đã bỏ, theo tên trong file, kèm tên người dùng biết.
const REMOVED_ENTITY_TYPES: [(&str, &str); 4] =
    [("BirthDate", "Ngày sinh"), ("Contact", "Liên lạc"), ("LicensePlate", "Biển số"), ("BankAccount", "Tài khoản")];

/// Nhãn che tự đặt của Khác mà hướng dẫn cũ dùng cho số nay là Giấy tờ.
const OLD_OTHER_CATEGORIES: [&str; 3] = ["Số khung", "Số máy", "IMEI"];

/// Các Nhãn che cũ có trong file, cách nhau dấu phẩy; `None` nếu không có
/// (hay file không phải JSON: để lỗi đọc file báo).
fn removed_entity_types(bytes: &[u8]) -> Option<String> {
    let json: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let mut old: Vec<String> = Vec::new();
    for e in json.get("entities")?.as_array()? {
        let entity_type = e.get("entity_type").and_then(|t| t.as_str()).unwrap_or_default();
        let category = e.get("category").and_then(|c| c.as_str()).unwrap_or_default();
        let name = match REMOVED_ENTITY_TYPES.iter().find(|(id, _)| *id == entity_type) {
            Some((_, name)) => name.to_string(),
            None if entity_type == "Other" && OLD_OTHER_CATEGORIES.contains(&category) => format!("Khác: {category}"),
            None => continue,
        };
        if !old.contains(&name) {
            old.push(name);
        }
    }
    (!old.is_empty()).then(|| old.join(", "))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TruthEntity {
    pub entity_type: EntityType,
    /// Giá trị gốc.
    pub value: String,
    /// Nhãn che tự đặt (Nhãn che Khác).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Tên nhãn tuỳ chỉnh.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_label: Option<String>,
    /// Vùng che của mỗi Lần nhắc là chuẩn; các đoạn ký tự OCR (nếu có) chỉ
    /// để mở lại và sửa trong app.
    pub mentions: Vec<Mention>,
}

impl TruthEntity {
    pub fn new(entity_type: EntityType, value: impl Into<String>, mentions: Vec<Mention>) -> Self {
        Self { entity_type, value: value.into(), category: None, custom_label: None, mentions }
    }
}
