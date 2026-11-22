//! `hoso eval`: chấm điểm nhận diện tự động trên các Tài liệu có dữ liệu chuẩn.

use std::path::{Path, PathBuf};

use anyhow::Context;
use engine::{
    Case, DocumentText, Engine, GroundTruth, Mention, Scorecard, Suggestion, TypeScore, document_sibling,
    ground_truth_path, is_redacted_output, misses, score,
};
use crate::ChosenOcr;
use serde::{Deserialize, Serialize};

pub fn run(engine: &Engine, ocr: &ChosenOcr, paths: &[PathBuf], show_misses: bool) -> anyhow::Result<()> {
    let mut total = Scorecard::default();
    let mut scored = 0;
    for pdf in documents(paths)? {
        let name = file_name(&pdf);
        let truth_path = ground_truth_path(&pdf);
        if !truth_path.exists() {
            println!("Bỏ qua {name}: chưa có dữ liệu chuẩn ({}).\n", file_name(&truth_path));
            continue;
        }
        let truth = GroundTruth::from_json(&std::fs::read(&truth_path)?)
            .with_context(|| truth_path.display().to_string())?;
        let text = ocr_cached(engine, ocr, &pdf)?.normalized();
        let truth = truth.clipped_to_words(&text);
        let suggestions = suggested_and_propagated(text.clone());
        let card = score(&truth, &suggestions);
        println!("== {name}");
        print_table(&card);
        if show_misses {
            print_misses(&truth, &suggestions, &text);
        }
        total.merge(&card);
        scored += 1;
    }
    if scored > 1 {
        println!("== Tổng {scored} Tài liệu");
        print_table(&total);
    }
    Ok(())
}

/// Đề xuất như khi mở Tài liệu trong app, với mọi Loại (để đo mọi luật, bất
/// kể Cài đặt của app): Đề xuất của luật, rồi Lan truyền. Mỗi Lần nhắc của mỗi
/// Thực thể là một Đề xuất để chấm.
fn suggested_and_propagated(text: DocumentText) -> Vec<Suggestion> {
    let mut case = Case::new(text);
    case.suggest_and_propagate(&engine::EntityType::ALL);
    case.entities()
        .into_iter()
        .flat_map(|e| {
            let (entity_type, category) = (e.entity_type, e.category);
            e.mentions.into_iter().map(move |mention| Suggestion { entity_type, category: category.clone(), mention })
        })
        .collect()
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
        let is_pdf = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
        is_pdf && !is_redacted_output(p)
    });
    out.sort();
    Ok(out)
}

pub(crate) fn file_name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Kết quả OCR lưu cạnh Tài liệu (`<tên>.ocr.json` với Tesseract, mỗi engine
/// một đuôi riêng), kèm mã băm của file PDF và dấu hiệu của engine OCR để biết
/// khi nào phải OCR lại.
#[derive(Serialize, Deserialize)]
struct OcrCache {
    pdf_hash: String,
    ocr: String,
    text: DocumentText,
}

pub(crate) fn ocr_cached(engine: &Engine, ocr: &ChosenOcr, pdf_path: &Path) -> anyhow::Result<DocumentText> {
    let pdf = std::fs::read(pdf_path).with_context(|| format!("đọc {}", pdf_path.display()))?;
    let hash = format!("{:016x}", fnv1a(&pdf));
    let fingerprint = ocr.engine().fingerprint();
    let cache_path = document_sibling(pdf_path, ocr.cache_suffix());
    if let Ok(bytes) = std::fs::read(&cache_path)
        && let Ok(cache) = serde_json::from_slice::<OcrCache>(&bytes)
        && cache.pdf_hash == hash
        && cache.ocr == fingerprint
    {
        return Ok(cache.text);
    }
    let name = file_name(pdf_path);
    let progress = |done, total| eprintln!("OCR {name} {done}/{total}");
    let document = engine.load(pdf).with_context(|| format!("không đọc được PDF {}", pdf_path.display()))?;
    let started = std::time::Instant::now();
    let text = engine.ocr_document(&document, ocr.engine(), &progress, &Default::default())?;
    let (pages, seconds) = (text.pages.len(), started.elapsed().as_secs_f32());
    eprintln!("OCR {name}: {pages} trang, {seconds:.1} giây ({:.2} giây/trang)", seconds / pages.max(1) as f32);
    let cache = OcrCache { pdf_hash: hash, ocr: fingerprint, text };
    // Không lưu được thì chỉ chậm hơn lần sau, không phải lỗi.
    if let Err(e) = serde_json::to_vec(&cache).map_err(anyhow::Error::from).and_then(|json| {
        std::fs::write(&cache_path, json).map_err(anyhow::Error::from)
    }) {
        eprintln!("Cảnh báo: không lưu được kết quả OCR vào {}: {e}", cache_path.display());
    }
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
        print_row(t.label_prefix(), &s);
    }
    print_row("Tổng", &card.total());
    println!();
}

fn print_row(label: &str, s: &TypeScore) {
    println!(
        "{:<11} {:>6} {:>7} {:>7} {:>9} {:>8} {:>5} {:>10}",
        label,
        s.truth_mentions,
        s.covered,
        percent(s.recall()),
        s.covered_same_type,
        s.suggested,
        s.correct,
        percent(s.precision())
    );
}

fn percent(r: Option<f32>) -> String {
    r.map_or("—".into(), |r| format!("{:.1}%", r * 100.0))
}

/// Mỗi dòng: `sót`/`thừa`, Loại, trang, rồi dòng chứa Lần nhắc đã che chữ, Lần
/// nhắc nằm trong `⟦ ⟧`. Với Lần nhắc bị sót, `+` nghĩa là Thực thể của nó đã
/// được che ở chỗ khác.
fn print_misses(truth: &GroundTruth, suggestions: &[Suggestion], text: &DocumentText) {
    let m = misses(truth, suggestions);
    for x in &m.missed {
        let found = if x.entity_found { "+" } else { "-" };
        println!("sót  {found} {:<9} {}", x.entity_type.label_prefix(), in_context(x.mention, text));
    }
    for s in &m.wrong {
        println!("thừa   {:<9} {}", s.entity_type.label_prefix(), in_context(&s.mention, text));
    }
    println!();
}

/// "tr N | <dòng>" đã che chữ. Lần nhắc ở đầu dòng thì kèm cuối dòng trước.
/// Từ của Lần nhắc tìm theo Vùng che chứ không theo chỉ số từ: dữ liệu chuẩn
/// đánh dấu trên chữ của một engine OCR vẫn đúng chỗ khi đo engine khác.
fn in_context(m: &Mention, text: &DocumentText) -> String {
    let under = |page: usize, i: usize| {
        let w = &text.pages[page].words[i];
        m.regions.iter().any(|r| r.page == page && w.is_under(&r.rect))
    };
    let words: Vec<(usize, usize)> = (0..text.pages.len())
        .flat_map(|p| (0..text.pages[p].words.len()).map(move |i| (p, i)))
        .filter(|&(p, i)| under(p, i))
        .collect();
    let Some(&(p, first)) = words.first() else {
        let page = m.regions.first().map_or(0, |r| r.page);
        return format!("tr {:>2} | (không có chữ OCR dưới Vùng che)", page + 1);
    };
    let page = &text.pages[p];
    let line_of = |i: usize| page.words[i].line;
    let words_of = |line: u32| -> Vec<usize> { (0..page.words.len()).filter(|&i| line_of(i) == line).collect() };
    let masked_line = |idx: &[usize]| -> Vec<String> {
        crate::masked::mask_words(&idx.iter().map(|&i| page.words[i].text.as_str()).collect::<Vec<_>>())
    };
    let inside = |i: usize| words.contains(&(p, i));

    let line = words_of(line_of(first));
    let mut out = String::new();
    if line.first() == Some(&first) && first > 0 {
        let prev = words_of(line_of(first - 1));
        let tail = masked_line(&prev);
        out.push_str(&tail[tail.len().saturating_sub(5)..].join(" "));
        out.push_str(" ⏎ ");
    }
    let masked = masked_line(&line);
    let mut open = false;
    for (k, (&i, w)) in line.iter().zip(&masked).enumerate() {
        if k > 0 {
            out.push(' ');
        }
        if inside(i) && !open {
            out.push('⟦');
            open = true;
        }
        out.push_str(w);
        let next_inside = line.get(k + 1).is_some_and(|&j| inside(j));
        if open && !next_inside {
            out.push('⟧');
            open = false;
        }
    }
    let lines = words.iter().map(|&(p, i)| (p, text.pages[p].words[i].line)).collect::<std::collections::BTreeSet<_>>();
    let more = if lines.len() > 1 { format!(" (+{} dòng)", lines.len() - 1) } else { String::new() };
    format!("tr {:>2} | {out}{more}", p + 1)
}
