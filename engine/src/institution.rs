//! Tòa án và Viện kiểm sát: nhận ra các cách viết của cùng một cơ quan, xác
//! định cấp (khu vực hay tỉnh), và Nhãn chữ cái ("Tòa án khu vực A").

use crate::{EntityType, fold};

/// Dấu hiệu tên cơ quan (dạng bỏ dấu, dài trước) theo Loại thực thể.
pub(crate) const CUES: &[(EntityType, &[&[&str]])] = &[
    (EntityType::Court, &[&["toa", "an", "nhan", "dan"], &["tand"]]),
    (EntityType::Procuracy, &[&["vien", "kiem", "sat", "nhan", "dan"], &["vksnd"]]),
];

/// Chữ đầu tên cơ quan, bỏ đi khi lấy địa danh (kể cả cách viết tắt, viết thiếu
/// "nhân dân" như "Tòa án tỉnh …", "VKS tỉnh …").
const NAME_WORDS: &[&str] = &["toa", "an", "nhan", "dan", "tand", "vien", "kiem", "sat", "vksnd", "vks"];

/// Thành phố trực thuộc trung ương: Tòa án, VKS ở đây là cấp tỉnh.
const CENTRAL_CITIES: &[&str] = &["ha noi", "ho chi minh", "hcm", "hai phong", "da nang", "can tho", "hue"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    Region,
    Province,
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Level::Region => "khu vực",
            Level::Province => "tỉnh",
        }
    }
}

pub(crate) fn is_institution(t: EntityType) -> bool {
    matches!(t, EntityType::Court | EntityType::Procuracy)
}

fn short_name(t: EntityType) -> &'static str {
    if t == EntityType::Court { "Tòa án" } else { "VKS" }
}

/// Phần địa danh sau tên cơ quan: "khu vuc 10 ha noi", "tinh bac ninh".
fn location(value: &str) -> Vec<String> {
    let words: Vec<String> =
        fold(value).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    let skip = words.iter().take_while(|w| NAME_WORDS.contains(&w.as_str())).count();
    words[skip..].to_vec()
}

/// Địa danh đã chuẩn hoá: "tp" viết thành "thanh pho"; thành phố trực thuộc
/// trung ương cắt đúng tên thành phố (bỏ chữ viết hoa thừa phía sau như "Quyết").
fn normalized_location(value: &str) -> Vec<String> {
    let mut loc = location(value);
    if loc.first().is_some_and(|w| w == "tp") {
        loc.splice(0..1, ["thanh".to_string(), "pho".to_string()]);
    }
    if loc.len() >= 2 && loc[0] == "thanh" && loc[1] == "pho" {
        let rest = loc[2..].join(" ");
        if let Some(city) = CENTRAL_CITIES.iter().find(|c| rest == **c || rest.starts_with(&format!("{c} "))) {
            loc.truncate(2);
            loc.extend(city.split(' ').map(String::from));
        }
    }
    loc
}

/// Khoá gộp các cách viết của cùng một cơ quan ("TÒA ÁN NHÂN DÂN KHU VỰC 10- HÀ
/// NỘI", "TAND khu vực 10", "… khu vực 10 thành phố Hà Nội", "TAND TP Hà Nội").
/// Cấp khu vực: chỉ so số khu vực, vì tên tỉnh lúc có lúc không (một Hồ sơ hầu
/// như không có hai "khu vực 10" của hai tỉnh). Cấp khác: so địa danh đã chuẩn hoá.
pub(crate) fn key(value: &str) -> String {
    let loc = normalized_location(value);
    match loc.as_slice() {
        [khu, vuc, number, ..] if khu == "khu" && vuc == "vuc" => format!("khu vuc {number}"),
        _ => loc.join(" "),
    }
}

/// Cấp theo địa danh: tỉnh, hoặc thành phố trực thuộc trung ương, là cấp tỉnh;
/// còn lại (khu vực, huyện, thành phố thuộc tỉnh…) là cấp khu vực.
fn level(value: &str) -> Level {
    let loc = normalized_location(value);
    let city = loc.get(2..).map(|r| r.join(" ")).unwrap_or_default();
    match loc.first().map(String::as_str) {
        Some("tinh") => Level::Province,
        Some("thanh") if loc.get(1).is_some_and(|w| w == "pho") && CENTRAL_CITIES.contains(&city.as_str()) => {
            Level::Province
        }
        _ => Level::Region,
    }
}

/// Nhãn thứ `n` (từ 1) của cơ quan: "Tòa án khu vực A", "VKS tỉnh B".
pub(crate) fn label(entity_type: EntityType, value: &str, n: usize) -> String {
    format!("{} {} {}", short_name(entity_type), level(value).name(), letters(n))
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
