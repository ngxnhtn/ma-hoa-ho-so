//! Khu vực: địa danh hành chính đứng riêng, như phần địa danh sau tên cơ quan
//! ("khu vực 10 - Hà Nội", "xã Phú Minh") hay nơi nhắc trong thân bài. Nhận ra
//! các cách viết của cùng một khu vực, xác định cấp, và Nhãn chữ cái theo cấp
//! ("khu vực A", "xã A", "tỉnh A"). Tên cơ quan ("Tòa án nhân dân") vẫn để nhìn
//! thấy; các cơ quan cùng khu vực chung Nhãn.

use crate::fold;
use crate::search::levenshtein;

/// Dấu hiệu tên cơ quan đứng trước địa danh (dạng bỏ dấu, dài trước).
pub(crate) const CUES: &[&[&str]] = &[
    &["thi", "hanh", "an", "dan", "su"],
    &["vien", "kiem", "sat", "nhan", "dan"],
    &["uy", "ban", "nhan", "dan"],
    &["toa", "an", "nhan", "dan"],
    &["cong", "an"],
    &["tand"],
    &["vksnd"],
    &["ubnd"],
    &["thads"],
];

/// Chữ đầu tên cơ quan, bỏ đi khi lấy địa danh: giá trị cũ (dữ liệu chuẩn lưu
/// cả tên cơ quan) hoặc người dùng chọn cả cụm "Tòa án tỉnh …".
const NAME_WORDS: &[&str] =
    &["toa", "an", "nhan", "dan", "tand", "vien", "kiem", "sat", "vksnd", "vks", "cong", "uy", "ban", "ubnd", "thads"];

/// Thành phố trực thuộc trung ương: Tòa án, VKS ở đây là cấp tỉnh.
const CENTRAL_CITIES: &[&str] = &["ha noi", "ho chi minh", "hcm", "hai phong", "da nang", "can tho", "hue"];

/// Cấp hành chính theo chữ mở đầu địa danh đã chuẩn hoá (dài trước) và tên dùng trong Nhãn.
const LEVELS: &[(&[&str], &str)] = &[
    (&["khu", "vuc"], "khu vực"),
    (&["thi", "xa"], "thị xã"),
    (&["thi", "tran"], "thị trấn"),
    (&["thanh", "pho"], "thành phố"),
    (&["tinh"], "tỉnh"),
    (&["huyen"], "huyện"),
    (&["quan"], "quận"),
    (&["phuong"], "phường"),
    (&["xa"], "xã"),
];

/// Địa danh, bỏ dấu và dấu câu: "khu vuc 10 ha noi", "tinh bac ninh".
fn location(value: &str) -> Vec<String> {
    let words: Vec<String> =
        fold(value).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    let skip = words.iter().take_while(|w| NAME_WORDS.contains(&w.as_str())).count();
    words[skip..].to_vec()
}

/// Địa danh đã chuẩn hoá: "tp", "tx", "tt" viết đầy đủ; thành phố trực thuộc
/// trung ương cắt đúng tên thành phố (bỏ chữ viết hoa thừa phía sau như "Quyết").
fn normalized_location(value: &str) -> Vec<String> {
    let mut loc = location(value);
    let full = match loc.first().map(String::as_str) {
        Some("tp") => Some(["thanh", "pho"]),
        Some("tx") => Some(["thi", "xa"]),
        Some("tt") => Some(["thi", "tran"]),
        _ => None,
    };
    if let Some(full) = full {
        loc.splice(0..1, full.map(String::from));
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
fn starts_with_city<S: AsRef<str>>(words: &[S], city: &str) -> bool {
    let city: Vec<&str> = city.split(' ').collect();
    words.len() >= city.len()
        && words.iter().zip(&city).all(|(w, c)| {
            let w = w.as_ref();
            w == *c || (c.chars().count() >= 3 && levenshtein(w, c) <= 1)
        })
}

/// Số chữ của tên thành phố trực thuộc trung ương mở đầu `words` (dạng bỏ dấu).
pub(crate) fn central_city_len(words: &[&str]) -> Option<usize> {
    CENTRAL_CITIES.iter().find(|c| starts_with_city(words, c)).map(|c| c.split(' ').count())
}

/// Khoá gộp các cách viết của cùng một khu vực ("TÒA ÁN NHÂN DÂN KHU VỰC 10- HÀ
/// NỘI", "TAND khu vực 10", "… khu vực 10 thành phố Hà Nội"; "xã Phú Minh" và
/// "xã Phú Minh, huyện Gia Lâm"). Cấp khu vực: chỉ so số khu vực, vì tên tỉnh
/// lúc có lúc không (một Hồ sơ hầu như không có hai "khu vực 10" của hai tỉnh).
/// Cấp khác: so địa danh đã chuẩn hoá, tới chữ chỉ cấp trên ("huyện" trong
/// "xã Phú Minh huyện Gia Lâm"; chữ ngay sau chữ chỉ cấp là tên: "xã Quan Sơn").
pub(crate) fn key(value: &str) -> String {
    let loc = normalized_location(value);
    if let [khu, vuc, number, ..] = loc.as_slice()
        && khu == "khu"
        && vuc == "vuc"
    {
        return format!("khu vuc {number}");
    }
    let words: Vec<&str> = loc.iter().map(String::as_str).collect();
    let own = LEVELS.iter().find(|(p, _)| words.starts_with(p)).map_or(0, |(p, _)| p.len());
    let upper = (own + 1..words.len()).find(|&i| {
        LEVELS.iter().any(|(p, _)| words[i..].starts_with(p)) || ["tp", "tx", "tt", "h", "t", "q", "p", "x"].contains(&words[i])
    });
    words[..upper.unwrap_or(words.len())].join(" ")
}

/// Tên cấp của địa danh dùng trong Nhãn. Tỉnh, và thành phố trực thuộc trung
/// ương, là "tỉnh"; địa danh không có chữ chỉ cấp là "khu vực".
fn level(value: &str) -> &'static str {
    let loc = normalized_location(value);
    let words: Vec<&str> = loc.iter().map(String::as_str).collect();
    let Some((prefix, name)) = LEVELS.iter().find(|(p, _)| words.starts_with(p)) else { return "khu vực" };
    if *name == "thành phố" && central_city_len(&words[prefix.len()..]).is_some() { "tỉnh" } else { name }
}

/// Cấp tỉnh (tỉnh, thành phố trực thuộc trung ương): đứng riêng thì không che.
pub(crate) fn is_provincial(value: &str) -> bool {
    level(value) == "tỉnh"
}

/// Nhãn thứ `n` (từ 1) của khu vực: "khu vực A", "xã B" (viết thường vì đứng
/// giữa câu: "Tòa án nhân dân khu vực A").
pub(crate) fn label(value: &str, n: usize) -> String {
    format!("{} {}", level(value), letters(n))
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
