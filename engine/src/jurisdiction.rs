//! Khu vực: phần địa danh trong tên một cơ quan nhà nước ("Tòa án nhân dân [khu
//! vực 10 - Hà Nội]", "Công an [xã Phú Minh]"). Nhận ra các cách viết của cùng
//! một khu vực, xác định cấp, và Tên nhãn chữ cái theo cấp ("khu vực A", "huyện
//! A", "tỉnh A"). Tên cơ quan vẫn để nhìn thấy; các cơ quan cùng khu vực chung
//! Tên nhãn.

use crate::fold;
use crate::search::levenshtein;

/// Tên cơ quan nhà nước tự nhận ra Khu vực đứng sau (dạng bỏ dấu, dài trước):
/// Tòa án, Viện kiểm sát, cơ quan thi hành án (dân sự, hình sự), Công an (cả Cơ
/// quan Cảnh sát điều tra, Nhà tạm giữ, Trại tạm giam của Công an: địa danh đứng
/// sau "Công an"), Ủy ban nhân dân, và Tòa án, Viện kiểm sát, Cơ quan điều tra
/// quân sự ("khu vực 1 Quân khu 7"). Cơ quan khác (Chi cục Thuế…) người dùng tự
/// đánh dấu.
pub(crate) const CUES: &[&[&str]] = &[
    &["co", "quan", "dieu", "tra", "hinh", "su"],
    &["thi", "hanh", "an", "dan", "su"],
    &["thi", "hanh", "an", "hinh", "su"],
    &["vien", "kiem", "sat", "nhan", "dan"],
    &["vien", "kiem", "sat", "quan", "su"],
    &["uy", "ban", "nhan", "dan"],
    &["toa", "an", "nhan", "dan"],
    &["toa", "an", "quan", "su"],
    &["cong", "an"],
    &["tand"],
    &["vksnd"],
    &["ubnd"],
    &["thads"],
    &["thahs"],
];

/// Chữ đầu tên cơ quan, bỏ đi khi lấy địa danh: giá trị cũ (dữ liệu chuẩn lưu
/// cả tên cơ quan) hoặc người dùng chọn cả cụm "Tòa án tỉnh …".
const NAME_WORDS: &[&str] =
    &["toa", "an", "nhan", "dan", "tand", "vien", "kiem", "sat", "vksnd", "vks", "cong", "uy", "ban", "ubnd", "thads"];

/// Thành phố trực thuộc trung ương: Tòa án, VKS ở đây là cấp tỉnh.
const CENTRAL_CITIES: &[&str] = &["ha noi", "ho chi minh", "hcm", "hai phong", "da nang", "can tho", "hue"];

/// Tên tỉnh, thành phố trực thuộc trung ương (bỏ dấu, kể cả tên trước sáp nhập
/// 2025, vì bản án cũ vẫn dùng): nhận ra tên tỉnh đi sau cấp dưới mà không kèm
/// chữ "tỉnh" ("huyện Châu Đức, Bà Rịa - Vũng Tàu").
const PROVINCES: &[&str] = &[
    "an giang", "ba ria vung tau", "bac giang", "bac kan", "bac lieu", "bac ninh", "ben tre", "binh dinh",
    "binh duong", "binh phuoc", "binh thuan", "ca mau", "can tho", "cao bang", "da nang", "dak lak", "dak nong",
    "dien bien", "dong nai", "dong thap", "gia lai", "ha giang", "ha nam", "ha noi", "ha tinh", "hai duong",
    "hai phong", "hau giang", "hoa binh", "hung yen", "khanh hoa", "kien giang", "kon tum", "lai chau", "lam dong",
    "lang son", "lao cai", "long an", "nam dinh", "nghe an", "ninh binh", "ninh thuan", "phu tho", "phu yen",
    "quang binh", "quang nam", "quang ngai", "quang ninh", "quang tri", "soc trang", "son la", "tay ninh",
    "thai binh", "thai nguyen", "thanh hoa", "thua thien hue", "tien giang", "ho chi minh", "hcm", "tra vinh",
    "tuyen quang", "vinh long", "vinh phuc", "yen bai", "hue",
];

/// Tên cấp của tỉnh, thành phố trực thuộc trung ương trong Tên nhãn.
const PROVINCE: &str = "tỉnh";

/// Cấp hành chính theo chữ mở đầu địa danh đã chuẩn hoá (dài trước) và tên dùng trong Tên nhãn.
const LEVELS: &[(&[&str], &str)] = &[
    (&["khu", "vuc"], "khu vực"),
    (&["thi", "xa"], "thị xã"),
    (&["thi", "tran"], "thị trấn"),
    (&["thanh", "pho"], "thành phố"),
    (&["tinh"], PROVINCE),
    (&["huyen"], "huyện"),
    (&["quan"], "quận"),
    (&["phuong"], "phường"),
    (&["xa"], "xã"),
];

/// Chữ chỉ cấp như viết trong văn bản (bỏ dấu, dài trước), kể cả viết tắt.
pub(crate) const DIVISIONS: &[&[&str]] = &[
    &["thanh", "pho"],
    &["thi", "xa"],
    &["thi", "tran"],
    &["tinh"],
    &["tp"],
    &["tx"],
    &["tt"],
    &["huyen"],
    &["quan"],
    &["phuong"],
    &["xa"],
];

/// Chữ viết tắt một ký tự chỉ cấp ("T. Hà Nam", "H. Thanh Oai"): chỉ nhận ở cấp
/// đi sau một cấp khác, khi có dấu chấm.
pub(crate) const DIVISION_ABBREVIATIONS: &[&str] = &["h", "t", "q", "p", "x"];

/// Địa danh, bỏ dấu và dấu câu: "khu vuc 10 ha noi", "tinh bac ninh".
fn location(value: &str) -> Vec<String> {
    let words: Vec<String> =
        fold(value).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    let skip = words.iter().take_while(|w| NAME_WORDS.contains(&w.as_str())).count();
    words[skip..].to_vec()
}

/// Địa danh đã chuẩn hoá: "tp", "tx", "tt", "kv" viết đầy đủ, "khu vực" bị OCR
/// đọc sai một ký tự ("kbu vực") viết đúng; thành phố trực thuộc trung ương cắt
/// đúng tên thành phố (bỏ chữ viết hoa thừa phía sau như "Quyết").
fn normalized_location(value: &str) -> Vec<String> {
    let mut loc = location(value);
    let full = match loc.first().map(String::as_str) {
        Some("tp") => Some(["thanh", "pho"]),
        Some("tx") => Some(["thi", "xa"]),
        Some("tt") => Some(["thi", "tran"]),
        Some("kv") => Some(["khu", "vuc"]),
        _ => None,
    };
    if let Some(full) = full {
        loc.splice(0..1, full.map(String::from));
    } else if let [a, b, ..] = loc.as_slice()
        && is_khu_vuc(a, b)
    {
        loc.splice(0..2, ["khu", "vuc"].map(String::from));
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

/// "khu vực" (bỏ dấu), cho phép OCR đọc sai một ký tự ở một trong hai chữ ("kbu vực").
pub(crate) fn is_khu_vuc(a: &str, b: &str) -> bool {
    let near = |w: &str, target: &str| w == target || levenshtein(w, target) <= 1;
    (a == "khu" && near(b, "vuc")) || (near(a, "khu") && b == "vuc")
}

/// Số chữ của tên tỉnh, thành phố trực thuộc trung ương mở đầu `words` (dạng bỏ
/// dấu, đã bỏ dấu câu: "ba ria vung tau"), tên dài nhất trước.
pub(crate) fn province_len(words: &[&str]) -> Option<usize> {
    PROVINCES.iter().filter(|p| starts_with_city(words, p)).map(|p| p.split(' ').count()).max()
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
        DIVISIONS.iter().any(|d| words[i..].starts_with(d)) || DIVISION_ABBREVIATIONS.contains(&words[i])
    });
    words[..upper.unwrap_or(words.len())].join(" ")
}

/// Tên cấp của địa danh dùng trong Tên nhãn. Tỉnh, và thành phố trực thuộc trung
/// ương, là "tỉnh"; địa danh không có chữ chỉ cấp là "khu vực".
fn level(value: &str) -> &'static str {
    let loc = normalized_location(value);
    let words: Vec<&str> = loc.iter().map(String::as_str).collect();
    let Some((prefix, name)) = LEVELS.iter().find(|(p, _)| words.starts_with(p)) else { return "khu vực" };
    let rest = &words[prefix.len()..];
    let central = CENTRAL_CITIES.iter().any(|c| starts_with_city(rest, c));
    if *name == "thành phố" && central { PROVINCE } else { name }
}

/// Cấp tỉnh (tỉnh, thành phố trực thuộc trung ương): đứng riêng thì không che.
pub(crate) fn is_provincial(value: &str) -> bool {
    level(value) == PROVINCE
}

/// Tên nhãn thứ `n` (từ 1) của khu vực: "khu vực A", "xã B" (viết thường vì đứng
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
