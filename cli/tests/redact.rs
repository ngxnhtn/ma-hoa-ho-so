#[path = "../../engine/tests/common/mod.rs"]
mod common;

use std::process::Command;

/// Chạy `hoso redact` trên một Tài liệu giả một trang với Vùng che `regions`
/// (JSON) và các cờ `flags`; trả về Bản đã che. `name`: thư mục tạm riêng của
/// từng test (các test chạy song song).
fn redact(name: &str, regions: &str, flags: &[&str]) -> Vec<u8> {
    let dir = std::env::temp_dir().join(format!("hoso-cli-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("vao.pdf");
    let regions_file = dir.join("vung.json");
    let output = dir.join("vao_da-che.pdf");
    std::fs::write(&input, common::mrc_pdf(1)).unwrap();
    std::fs::write(&regions_file, regions).unwrap();

    let status = Command::new(env!("CARGO_BIN_EXE_hoso"))
        .args(["redact"])
        .arg(&input)
        .arg("--regions")
        .arg(&regions_file)
        .arg("-o")
        .arg(&output)
        .args(flags)
        .status()
        .unwrap();

    assert!(status.success());
    let out = std::fs::read(&output).unwrap();
    std::fs::remove_dir_all(&dir).ok();
    out
}

#[test]
fn cli_redact_writes_a_redacted_pdf_from_a_regions_file() {
    let out = redact("vung", r#"[{"page":0,"x":120,"y":30,"width":60,"height":20}]"#, &[]);

    let engine = common::engine();
    let img = engine.render_page(&common::load(&engine, &out), 0, 150.0).unwrap();
    assert!(common::mean_luma(&img, 150.0, common::BLANK) < 30.0);
}

#[test]
fn cli_redact_writes_black_and_white_at_the_chosen_resolution() {
    let out = redact("den-trang", "[]", &["--color", "bw", "--dpi", "150"]);

    let engine = common::engine();
    let doc = common::load(&engine, &out);
    assert!((doc.pages()[0].native_dpi - 150.0).abs() < 1.0, "{}", doc.pages()[0].native_dpi);
    // Nền giấy trắng ngà thành trắng hẳn.
    let img = engine.render_page(&doc, 0, 150.0).unwrap();
    assert!(common::mean_luma(&img, 150.0, common::BLANK) > 254.0);
}

#[test]
fn cli_redact_writes_gray_at_the_chosen_jpeg_quality() {
    let low = redact("xam-50", "[]", &["--color", "gray", "--quality", "50"]);
    let high = redact("xam-95", "[]", &["--color", "gray", "--quality", "95"]);

    assert!(low.len() < high.len(), "{} >= {}", low.len(), high.len());
    // Nền giấy trắng ngà (250, 248, 240) thành xám: ba kênh bằng nhau.
    let engine = common::engine();
    let img = engine.render_page(&common::load(&engine, &low), 0, 150.0).unwrap();
    let [r, g, b] = img.get_pixel(260, 80).0;
    assert!(r == g && g == b, "{r} {g} {b}");
}
