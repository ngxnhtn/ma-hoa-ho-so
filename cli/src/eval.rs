//! `hoso eval`: chấm điểm nhận diện tự động trên các Tài liệu có dữ liệu chuẩn.

use std::path::{Path, PathBuf};

use anyhow::Context;
use engine::{
    DocumentText, Engine, EntityType, GroundTruth, OcrEngine, Scorecard, TypeScore, ground_truth_path, score, suggest,
};
use serde::{Deserialize, Serialize};

pub fn run(engine: &Engine, ocr: &dyn OcrEngine, paths: &[PathBuf]) -> anyhow::Result<()> {
    let mut total = Scorecard::default();
    let mut scored = 0;
    for pdf in documents(paths)? {
        let name = pdf.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let truth_path = ground_truth_path(&pdf);
        if !truth_path.exists() {
            println!("Bỏ qua {name}: chưa có dữ liệu chuẩn ({}).\n", file_name(&truth_path));
            continue;
        }
        let truth: GroundTruth = serde_json::from_slice(&std::fs::read(&truth_path)?)
            .with_context(|| format!("dữ liệu chuẩn không hợp lệ: {}", truth_path.display()))?;
        let text = ocr_cached(engine, ocr, &pdf)?.normalized();
        let card = score(&truth, &suggest(&text));
        println!("== {name}");
        print_table(&card);
        total.merge(&card);
        scored += 1;
    }
    if scored > 1 {
        println!("== Tổng {scored} Tài liệu");
        print_table(&total);
    }
    Ok(())
}

/// Các Tài liệu (PDF, trừ Bản đã che) trong các file/thư mục, theo tên.
fn documents(paths: &[PathBuf]) -> anyhow::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() {
            for entry in std::fs::read_dir(p).with_context(|| format!("đọc thư mục {}", p.display()))? {
                out.push(entry?.path());
            }
        } else {
            out.push(p.clone());
        }
    }
    out.retain(|p| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        name.to_lowercase().ends_with(".pdf") && !name.ends_with("_da-che.pdf")
    });
    out.sort();
    Ok(out)
}

fn sibling(pdf: &Path, ext: &str) -> PathBuf {
    let stem = pdf.file_stem().unwrap_or_default().to_string_lossy();
    pdf.with_file_name(format!("{stem}.{ext}"))
}

fn file_name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Kết quả OCR lưu cạnh Tài liệu, kèm mã băm của file PDF để biết khi nào phải OCR lại.
#[derive(Serialize, Deserialize)]
struct OcrCache {
    pdf_hash: String,
    text: DocumentText,
}

fn ocr_cached(engine: &Engine, ocr: &dyn OcrEngine, pdf_path: &Path) -> anyhow::Result<DocumentText> {
    let pdf = std::fs::read(pdf_path).with_context(|| format!("đọc {}", pdf_path.display()))?;
    let hash = format!("{:016x}", fnv1a(&pdf));
    let cache_path = sibling(pdf_path, "ocr.json");
    if let Ok(bytes) = std::fs::read(&cache_path)
        && let Ok(cache) = serde_json::from_slice::<OcrCache>(&bytes)
        && cache.pdf_hash == hash
    {
        return Ok(cache.text);
    }
    let name = file_name(pdf_path);
    let progress = |done, total| eprintln!("OCR {name} {done}/{total}");
    let text = engine.ocr_document(&pdf, ocr, &progress, &Default::default())?;
    let cache = OcrCache { pdf_hash: hash, text };
    std::fs::write(&cache_path, serde_json::to_vec(&cache)?).with_context(|| format!("ghi {}", cache_path.display()))?;
    Ok(cache.text)
}

/// FNV-1a 64-bit: ổn định giữa các phiên bản Rust, đủ để biết file đã đổi.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

fn print_table(card: &Scorecard) {
    println!(
        "{:<11} {:>6} {:>7} {:>7} {:>9} {:>8} {:>5} {:>10}",
        "Loại", "Chuẩn", "Đã che", "Độ phủ", "Đúng Loại", "Đề xuất", "Đúng", "Chính xác"
    );
    for (t, s) in card.rows() {
        print_row(name(t), &s);
    }
    print_row("Tổng", &card.total());
    println!();
}

fn print_row(label: &str, s: &TypeScore) {
    println!(
        "{:<11} {:>6} {:>7} {:>7} {:>9} {:>8} {:>5} {:>10}",
        label,
        s.truth,
        s.covered,
        percent(s.recall()),
        s.covered_same_type,
        s.predicted,
        s.correct,
        percent(s.precision())
    );
}

fn name(t: EntityType) -> &'static str {
    t.label_prefix()
}

fn percent(r: Option<f32>) -> String {
    r.map_or("—".into(), |r| format!("{:.1}%", r * 100.0))
}
