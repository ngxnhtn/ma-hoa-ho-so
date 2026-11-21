#[path = "../../engine/tests/common/mod.rs"]
mod common;

use std::process::Command;

#[test]
fn cli_ocr_prints_words_with_boxes_and_confidence_as_json() {
    let dir = std::env::temp_dir().join(format!("hoso-cli-ocr-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("vao.pdf");
    std::fs::write(&input, common::text_pdf(&[&["Bị cáo Nguyễn Văn Thành"]])).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_hoso"))
        .arg("ocr")
        .arg(&input)
        .env("PDFIUM_LIB_DIR", concat!(env!("CARGO_MANIFEST_DIR"), "/../vendor/pdfium/lib"))
        .env("TESSDATA_DIR", concat!(env!("CARGO_MANIFEST_DIR"), "/../vendor/tessdata"))
        .output()
        .unwrap();

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let words = &json["pages"][0]["words"];
    let texts: Vec<_> = words.as_array().unwrap().iter().map(|w| w["text"].as_str().unwrap()).collect();
    assert_eq!(texts, ["Bị", "cáo", "Nguyễn", "Văn", "Thành"]);
    assert!(words[0]["bbox"]["x"].as_f64().unwrap() > 30.0);
    assert!(words[0]["confidence"].as_f64().unwrap() > 50.0);
    std::fs::remove_dir_all(&dir).ok();
}
