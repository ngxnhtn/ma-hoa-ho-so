#[path = "../../engine/tests/common/mod.rs"]
mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use engine::{Case, EntityType, GroundTruth, Mention, RedactionRegion, TruthEntity};

fn hoso(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hoso"))
        .args(args)
        .env("PDFIUM_LIB_DIR", concat!(env!("CARGO_MANIFEST_DIR"), "/../vendor/pdfium/lib"))
        .env("TESSDATA_DIR", concat!(env!("CARGO_MANIFEST_DIR"), "/../vendor/tessdata"))
        .output()
        .unwrap()
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hoso-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn eval_scores_every_document_with_ground_truth_in_a_directory() {
    let dir = temp_dir("eval");
    let (pdf, text) = common::text_pdf_with_text(&[&["Bị cáo Nguyễn Văn Thành"]]);
    std::fs::write(dir.join("a.pdf"), pdf).unwrap();
    std::fs::write(dir.join("a_da-che.pdf"), common::text_pdf(&[&["đã che"]])).unwrap();
    std::fs::write(dir.join("b.pdf"), common::text_pdf(&[&["không có dữ liệu chuẩn"]])).unwrap();
    // Vùng che chuẩn: đúng vị trí tên trên trang.
    let words = &text.pages[0].words;
    let region = RedactionRegion { page: 0, rect: words[2].bbox.union(&words[4].bbox) };
    let truth = GroundTruth {
        document: "a.pdf".into(),
        entities: vec![TruthEntity::new(
            EntityType::Person,
            "Nguyễn Văn Thành",
            vec![Mention { text: "Nguyễn Văn Thành".into(), spans: vec![], regions: vec![region] }],
        )],
    };
    std::fs::write(dir.join("a.truth.json"), serde_json::to_vec(&truth).unwrap()).unwrap();

    let out = hoso(&[Path::new("eval"), &dir]);

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = stdout(&out);
    assert!(s.contains("a.pdf") && s.contains("Người"), "{s}");
    assert!(s.contains("100.0%"), "luật 'Bị cáo' + tên che được tên: {s}");
    assert!(s.contains("b.pdf") && s.contains("chưa có dữ liệu chuẩn"), "{s}");
    assert!(!s.contains("a_da-che"), "bỏ qua Bản đã che: {s}");
    assert!(dir.join("a.ocr.json").exists(), "lưu kết quả OCR để lần sau khỏi chạy lại");

    let again = hoso(&[Path::new("eval"), &dir]);
    assert_eq!(stdout(&again), s, "lần chạy sau (dùng OCR đã lưu) cho cùng kết quả");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn verify_exits_with_an_error_when_a_value_is_still_visible() {
    let dir = temp_dir("verify");
    let engine = common::engine();
    let (pdf, text) = common::text_pdf_with_text(&[&["Bị cáo Nguyễn Văn Thành", "sinh năm 1986 tại Hà Nội"]]);
    let mut case = Case::new(text);
    common::add_entity(&mut case, "Nguyễn Văn Thành", EntityType::Person);
    let partial = dir.join("thieu_da-che.pdf");
    std::fs::write(&partial, engine.redact(&engine.load(pdf.clone()).unwrap(), &case.redaction_plan(&[])).unwrap()).unwrap();
    common::add_entity(&mut case, "Hà Nội", EntityType::Address);
    let full = dir.join("du_da-che.pdf");
    std::fs::write(&full, engine.redact(&engine.load(pdf.clone()).unwrap(), &case.redaction_plan(&[])).unwrap()).unwrap();
    let values = dir.join("gia-tri.txt");
    std::fs::write(&values, "Nguyễn Văn Thành\nHà Nội\n").unwrap();

    let leaky = hoso(&[Path::new("verify"), &partial, Path::new("--values"), &values]);
    assert_eq!(leaky.status.code(), Some(1), "{}", stdout(&leaky));
    assert!(stdout(&leaky).contains("Hà Nội"), "{}", stdout(&leaky));

    let clean = hoso(&[Path::new("verify"), &full, Path::new("--values"), &values]);
    assert!(clean.status.success(), "{}", stdout(&clean));

    let truth = dir.join("x.truth.json");
    std::fs::write(&truth, serde_json::to_vec(&case.ground_truth("x.pdf")).unwrap()).unwrap();
    let from_truth = hoso(&[Path::new("verify"), &partial, Path::new("--values"), &truth]);
    assert_eq!(from_truth.status.code(), Some(1), "đọc giá trị từ dữ liệu chuẩn");
    std::fs::remove_dir_all(&dir).ok();
}
