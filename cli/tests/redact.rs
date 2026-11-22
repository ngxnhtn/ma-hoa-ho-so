#[path = "../../engine/tests/common/mod.rs"]
mod common;

use std::process::Command;

#[test]
fn cli_redact_writes_a_redacted_pdf_from_a_regions_file() {
    let dir = std::env::temp_dir().join(format!("hoso-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("vao.pdf");
    let regions = dir.join("vung.json");
    let output = dir.join("vao_da-che.pdf");
    std::fs::write(&input, common::mrc_pdf(1)).unwrap();
    std::fs::write(&regions, r#"[{"page":0,"x":120,"y":30,"width":60,"height":20}]"#).unwrap();

    let status = Command::new(env!("CARGO_BIN_EXE_hoso"))
        .args(["redact"])
        .arg(&input)
        .arg("--regions")
        .arg(&regions)
        .arg("-o")
        .arg(&output)
        .env("PDFIUM_LIB_DIR", concat!(env!("CARGO_MANIFEST_DIR"), "/../vendor/pdfium/lib"))
        .status()
        .unwrap();

    assert!(status.success());
    let engine = common::engine();
    let img = engine.render_page(&common::load(&engine, &std::fs::read(&output).unwrap()), 0, 150.0).unwrap();
    assert!(common::mean_luma(&img, 150.0, common::BLANK) < 30.0);
    std::fs::remove_dir_all(&dir).ok();
}
