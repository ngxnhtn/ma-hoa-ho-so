//! Tòa án và Viện kiểm sát: nhận ra các cách viết của cùng một cơ quan, xác
//! định cấp (khu vực hay tỉnh), và Nhãn chữ cái ("Tòa án khu vực A").

use crate::{EntityType, fold};

/// Dấu hiệu tên cơ quan (dạng bỏ dấu), dài trước.
pub(crate) const COURT_CUES: &[&[&str]] = &[&["toa", "an", "nhan", "dan"], &["tand"]];
pub(crate) const PROCURACY_CUES: &[&[&str]] = &[&["vien", "kiem", "sat", "nhan", "dan"], &["vksnd"]];

fn words(value: &str) -> Vec<String> {
    fold(value).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// Phần địa danh sau dấu hiệu: "khu vuc 10 ha noi", "thanh pho ha noi".
fn location(value: &str) -> Vec<String> {
    let w = words(value);
    for cue in COURT_CUES.iter().chain(PROCURACY_CUES) {
        if w.len() >= cue.len() && w.iter().zip(cue.iter()).all(|(a, b)| a == b) {
            return w[cue.len()..].to_vec();
        }
    }
    w
}

/// Khoá gộp các cách viết của cùng một cơ quan ("TÒA ÁN NHÂN DÂN KHU VỰC 10- HÀ
/// NỘI", "TAND khu vực 10", "… khu vực 10 thành phố Hà Nội"). Cấp khu vực: chỉ
/// so số khu vực, vì tên tỉnh lúc có lúc không (một Hồ sơ hầu như không có hai
/// "khu vực 10" của hai tỉnh). Cấp khác: so cả địa danh, bỏ dấu, bỏ dấu câu.
pub(crate) fn key(value: &str) -> String {
    let loc = location(value);
    match loc.as_slice() {
        [khu, vuc, number, ..] if khu == "khu" && vuc == "vuc" => format!("khu vuc {number}"),
        _ => loc.join(" "),
    }
}

/// Cấp của cơ quan theo địa danh: tỉnh/thành phố trực thuộc trung ương hay khu vực.
fn level(value: &str) -> &'static str {
    match location(value).first().map(String::as_str) {
        Some("tinh" | "thanh" | "tp") => "tỉnh",
        _ => "khu vực",
    }
}

/// Nhãn thứ `n` (từ 1) của cơ quan: "Tòa án khu vực A", "VKS tỉnh B".
pub(crate) fn label(entity_type: EntityType, value: &str, n: usize) -> String {
    let short = if entity_type == EntityType::Court { "Tòa án" } else { "VKS" };
    format!("{short} {} {}", level(value), letters(n))
}

/// 1 → A, 26 → Z, 27 → AA.
fn letters(mut n: usize) -> String {
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    out.iter().rev().collect()
}
