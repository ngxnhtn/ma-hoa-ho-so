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
            Bundled::Pdfium => Some("pdfium/lib"),
            Bundled::Tesseract => None,
            Bundled::TessData => Some("tessdata"),
        }
    }
}

/// Tìm `what` theo thứ tự: biến môi trường ([`Bundled::env_var`]); thư mục
/// resource của bản đã đóng gói (`resources`: của app, hoặc thư mục chứa file
/// chạy của CLI); `vendor/` của repo khi dev. Tesseract không thấy ở đâu thì
/// dùng `tesseract` trên PATH.
pub fn locate(what: Bundled, resources: Option<&Path>) -> PathBuf {
    let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("../vendor");
    locate_from(what, std::env::var_os(what.env_var()).as_deref(), resources, &vendor)
}

/// Như [`locate`], với giá trị biến môi trường và thư mục `vendor/` cho sẵn.
pub fn locate_from(what: Bundled, env: Option<&OsStr>, resources: Option<&Path>, vendor: &Path) -> PathBuf {
    if let Some(path) = env.filter(|v| !v.is_empty()) {
        return path.into();
    }
    let bundled = resources.map(|dir| dir.join(what.in_resources())).filter(|p| p.exists());
    let dev = what.in_vendor().map(|p| vendor.join(p)).filter(|p| p.exists());
    bundled.or(dev).unwrap_or_else(|| match what {
        Bundled::Tesseract => "tesseract".into(),
        _ => vendor.join(what.in_vendor().unwrap_or_default()),
    })
}
