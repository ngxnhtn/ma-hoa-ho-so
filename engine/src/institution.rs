//! Khu vực của Tòa án, Viện kiểm sát: phần địa danh sau tên cơ quan ("khu vực
//! 10 - Hà Nội", "thành phố Hà Nội"). Nhận ra các cách viết của cùng một khu
//! vực, xác định cấp, và Nhãn chữ cái ("khu vực A", "tỉnh A"). Tên cơ quan
//! ("Tòa án nhân dân") vẫn để nhìn thấy; Tòa án và VKS cùng khu vực chung Nhãn.

use crate::fold;
use crate::search::levenshtein;

/// Dấu hiệu tên cơ quan đứng trước địa danh (dạng bỏ dấu, dài trước).
pub(crate) const CUES: &[&[&str]] =
    &[&["toa", "an", "nhan", "dan"], &["vien", "kiem", "sat", "nhan", "dan"], &["tand"], &["vksnd"]];

/// Chữ đầu tên cơ quan, bỏ đi khi lấy địa danh: giá trị cũ (dữ liệu chuẩn lưu
/// cả tên cơ quan) hoặc người dùng chọn cả cụm "Tòa án tỉnh …".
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

/// Địa danh, bỏ dấu và dấu câu: "khu vuc 10 ha noi", "tinh bac ninh".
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
        let rest = loc[2..].to_vec();
        if let Some(city) = CENTRAL_CITIES.iter().find(|c| starts_with_city(&rest, c)) {
            loc.truncate(2);
            loc.extend(city.split(' ').map(String::from));
        }
    }
    loc
}

/// Địa danh bắt đầu bằng tên thành phố `city`; mỗi chữ từ 3 ký tự được sai một
/// ký tự vì OCR ("Hà Nôl"), chữ ngắn hơn phải khớp đúng.
fn starts_with_city(words: &[String], city: &str) -> bool {
    let city: Vec<&str> = city.split(' ').collect();
    words.len() >= city.len()
        && words.iter().zip(&city).all(|(w, c)| {
            w == c || (c.chars().count() >= 3 && levenshtein(w, c) <= 1)
        })
}

/// Khoá gộp các cách viết của cùng một khu vực ("TÒA ÁN NHÂN DÂN KHU VỰC 10- HÀ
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

/// Nhãn thứ `n` (từ 1) của khu vực: "khu vực A", "tỉnh B" (viết thường vì
/// đứng giữa câu: "Tòa án nhân dân khu vực A").
pub(crate) fn label(value: &str, n: usize) -> String {
    format!("{} {}", level(value).name(), letters(n))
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
