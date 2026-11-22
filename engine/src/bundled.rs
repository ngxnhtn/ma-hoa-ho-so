//! Thứ đi kèm app: thư viện PDFium, chương trình Tesseract và dữ liệu tiếng
//! Việt của nó. Một chỗ tìm chung cho app, CLI và test.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Một thứ đi kèm app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bundled {
    /// Thư mục chứa thư viện PDFium (`libpdfium.dylib`, `pdfium.dll`).
    Pdfium,
    /// Chương trình Tesseract.
    Tesseract,
    /// Thư mục chứa `vie.traineddata`.
    TessData,
}

impl Bundled {
    /// Biến môi trường chỉ thẳng tới nó (thắng mọi chỗ khác).
    pub fn env_var(self) -> &'static str {
        match self {
            Bundled::Pdfium => "PDFIUM_LIB_DIR",
            Bundled::Tesseract => "TESSERACT_PATH",
            Bundled::TessData => "TESSDATA_DIR",
        }
    }

    /// Chỗ của nó trong thư mục resource của bản đã đóng gói. Thư viện của
    /// Tesseract nằm cạnh chương trình.
    fn in_resources(self) -> &'static str {
        match self {
            Bundled::Pdfium => "pdfium",
            Bundled::Tesseract if cfg!(windows) => "tesseract/tesseract.exe",
            Bundled::Tesseract => "tesseract/tesseract",
            Bundled::TessData => "tessdata",
        }
    }

    /// Chỗ của nó trong `vendor/` khi dev (`scripts/fetch-*.sh`); Tesseract khi
    /// dev là bản cài trên máy.
    fn in_vendor(self) -> Option<&'static str> {
        match self {
            Bundled::Pdfium if cfg!(windows) => Some("pdfium/bin"),
            Bundled::Pdfium => Some("pdfium/lib"),
            Bundled::Tesseract => None,
            Bundled::TessData => Some("tessdata"),
        }
    }
}

/// Tìm `what` theo thứ tự: biến môi trường ([`Bundled::env_var`]); thư mục
/// resource của bản đã đóng gói (`resources`: của app, hoặc thư mục chứa file
/// chạy của CLI); khi dev, `vendor/` của repo, và Tesseract cài trên máy (PATH).
///
/// Bản phát hành không tìm ngoài app: đường dẫn `vendor/` của máy build gắn
/// cứng vào bản phát hành, hay chương trình trùng tên trên PATH, đều có thể bị
/// lợi dụng để app nạp thư viện lạ. Thiếu thứ đi kèm thì trả về chỗ của nó
/// trong app, để báo lỗi rõ khi dùng.
pub fn locate(what: Bundled, resources: Option<&Path>) -> PathBuf {
    let vendor = cfg!(debug_assertions).then(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../vendor"));
    locate_from(what, std::env::var_os(what.env_var()).as_deref(), resources, vendor.as_deref())
}

/// Như [`locate`], với giá trị biến môi trường cho sẵn và `vendor` là thư mục
/// `vendor/` khi dev (`None`: bản phát hành, không tìm ngoài app).
pub fn locate_from(what: Bundled, env: Option<&OsStr>, resources: Option<&Path>, vendor: Option<&Path>) -> PathBuf {
    if let Some(path) = env.filter(|v| !v.is_empty()) {
        return path.into();
    }
    let bundled = resources.map(|dir| dir.join(what.in_resources()));
    if let Some(path) = bundled.as_ref().filter(|p| p.exists()) {
        return path.clone();
    }
    let dev = vendor.and_then(|v| what.in_vendor().map(|p| v.join(p)));
    if let Some(path) = dev.as_ref().filter(|p| p.exists()) {
        return path.clone();
    }
    if what == Bundled::Tesseract && vendor.is_some() {
        return "tesseract".into();
    }
    bundled.or(dev).unwrap_or_else(|| what.in_resources().into())
}
