//! `hoso seals`: đo việc tìm con dấu trên Tài liệu thật mà không mở ảnh trang.

#[path = "../../engine/tests/common/mod.rs"]
mod common;

use std::process::Command;

use common::drawing::*;

#[test]
fn seals_prints_each_seal_found_and_writes_a_preview_on_request() {
    let dir = common::temp_dir("seals");
    let mut img = page();
    round_seal(&mut img, (14.0, 24.0), 4.0, RED);
    std::fs::write(dir.join("a.pdf"), common::image_pdf(&img, DRAW_DPI)).unwrap();
    std::fs::write(dir.join("b.pdf"), common::image_pdf(&page(), DRAW_DPI)).unwrap();
    let preview = dir.join("xem");

    let out = Command::new(env!("CARGO_BIN_EXE_hoso"))
        .args(["seals".as_ref(), dir.as_os_str(), "--preview".as_ref(), preview.as_os_str()])
        .output()
        .unwrap();

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("a.pdf: 1 con dấu"), "{s}");
    assert!(s.contains("tr 1: 4.8 × 4.8 cm tại (11.6, 21.6) cm"), "{s}");
    assert!(s.contains("b.pdf: 0 con dấu"), "{s}");
    assert!(preview.join("a-tr1.jpg").exists(), "ảnh xem trước của trang có con dấu");
    assert!(preview.join("b-tr1.jpg").exists(), "cả trang không thấy con dấu, để đếm chỗ sót");
    std::fs::remove_dir_all(&dir).ok();
}
