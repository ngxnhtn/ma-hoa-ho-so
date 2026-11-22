//! Tìm thứ đi kèm app (PDFium, Tesseract, dữ liệu tiếng Việt): một chỗ dùng
//! chung cho app, CLI và test.

use std::path::{Path, PathBuf};

use engine::Bundled::{self, *};
use engine::locate_from;

/// Thư mục tạm riêng cho mỗi test, có sẵn các đường dẫn `paths` (tạo rỗng).
fn dir_with(name: &str, paths: &[&str]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("hoso-bundled-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for p in paths {
        let path = root.join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        if !p.ends_with('/') {
            std::fs::write(&path, b"").unwrap();
        } else {
            std::fs::create_dir_all(&path).unwrap();
        }
    }
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// Thư viện PDFium trong `vendor/` khi dev (scripts/fetch-pdfium.sh): `bin/` trên Windows.
const VENDOR_PDFIUM: &str = if cfg!(windows) { "pdfium/bin/" } else { "pdfium/lib/" };

/// Như khi dev: có thư mục `vendor/` của repo để tìm.
fn find(what: Bundled, env: Option<&str>, resources: Option<&Path>, vendor: &Path) -> PathBuf {
    locate_from(what, env.map(std::ffi::OsStr::new), resources, Some(vendor))
}

#[test]
fn an_environment_variable_points_straight_at_it() {
    let resources = dir_with("env-res", &["pdfium/"]);
    let vendor = dir_with("env-vendor", &[VENDOR_PDFIUM]);

    assert_eq!(find(Pdfium, Some("/khac/pdfium"), Some(&resources), &vendor), PathBuf::from("/khac/pdfium"));
}

#[test]
fn the_installed_app_uses_what_it_ships_with() {
    let resources = dir_with("res", &["pdfium/", "tessdata/", if cfg!(windows) { "tesseract/tesseract.exe" } else { "tesseract/tesseract" }]);
    let vendor = dir_with("res-vendor", &[VENDOR_PDFIUM, "tessdata/"]);

    assert_eq!(find(Pdfium, None, Some(&resources), &vendor), resources.join("pdfium"));
    assert_eq!(find(TessData, None, Some(&resources), &vendor), resources.join("tessdata"));
    let program = if cfg!(windows) { "tesseract/tesseract.exe" } else { "tesseract/tesseract" };
    assert_eq!(find(Tesseract, None, Some(&resources), &vendor), resources.join(program));
}

#[test]
fn during_development_the_vendor_folder_is_used() {
    let resources = dir_with("dev-res", &[]);
    let vendor = dir_with("dev-vendor", &[VENDOR_PDFIUM, "tessdata/"]);

    assert_eq!(find(Pdfium, None, Some(&resources), &vendor), vendor.join(VENDOR_PDFIUM.trim_end_matches('/')));
    assert_eq!(find(TessData, None, None, &vendor), vendor.join("tessdata"));
}

#[test]
fn during_development_tesseract_found_nowhere_else_comes_from_the_path() {
    let empty = dir_with("path", &[]);

    assert_eq!(find(Tesseract, None, Some(&empty), &empty), PathBuf::from("tesseract"));
}

#[test]
fn a_release_build_never_looks_outside_the_app() {
    let empty = dir_with("release", &[]);

    // Thiếu thứ đi kèm thì trỏ vào chỗ của nó trong app (báo lỗi khi dùng), không
    // tìm ở vendor/ của máy build hay chương trình trùng tên trên PATH.
    assert_eq!(locate_from(Pdfium, None, Some(&empty), None), empty.join("pdfium"));
    let program = if cfg!(windows) { "tesseract/tesseract.exe" } else { "tesseract/tesseract" };
    assert_eq!(locate_from(Tesseract, None, Some(&empty), None), empty.join(program));
}
