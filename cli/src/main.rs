//! `hoso`: công cụ dòng lệnh cho engine, dùng để test và chạy bộ đo.

mod eval;
mod masked;
mod seals;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Context;
use clap::{Args, Parser, Subcommand, ValueEnum};
use engine::{
    Bundled, ColorMode, Engine, ExportOptions, GroundTruth, LeakPlace, OcrEngine, RedactionPlan, RedactionRegion, Tesseract,
    is_redacted_output, locate,
};

#[derive(Parser)]
#[command(name = "hoso", about = "Che thông tin cá nhân trên Tài liệu PDF scan")]
struct Cli {
    /// Thư mục chứa thư viện PDFium (mặc định: biến PDFIUM_LIB_DIR, `pdfium/`
    /// cạnh file chạy, rồi `vendor/` khi dev).
    #[arg(long, global = true)]
    pdfium_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct OcrArgs {
    /// Engine OCR. Apple Vision chỉ có trên macOS.
    #[arg(long, value_enum, default_value_t = OcrChoice::Tesseract)]
    ocr_engine: OcrChoice,
    /// File chạy Tesseract (mặc định: biến TESSERACT_PATH, `tesseract/` cạnh
    /// file chạy, rồi bản cài trên máy).
    #[arg(long)]
    tesseract: Option<PathBuf>,
    /// Thư mục chứa `vie.traineddata` (mặc định: biến TESSDATA_DIR,
    /// `tessdata/` cạnh file chạy, rồi `vendor/` khi dev).
    #[arg(long)]
    tessdata_dir: Option<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
enum OcrChoice {
    Tesseract,
    /// Apple Vision (chỉ có trên macOS).
    Vision,
}

/// Engine OCR đã chọn, kèm đuôi file lưu kết quả OCR của nó (mỗi engine một
/// file, để so hai engine khỏi OCR lại).
pub(crate) struct ChosenOcr {
    engine: Box<dyn OcrEngine>,
    cache_suffix: &'static str,
}

impl ChosenOcr {
    pub(crate) fn engine(&self) -> &dyn OcrEngine {
        &*self.engine
    }

    pub(crate) fn cache_suffix(&self) -> &'static str {
        self.cache_suffix
    }
}

impl OcrArgs {
    fn chosen(self) -> anyhow::Result<ChosenOcr> {
        let found = |what| locate(what, Some(&exe_dir()));
        let tessdata = self.tessdata_dir.unwrap_or_else(|| found(Bundled::TessData));
        let program = self.tesseract.unwrap_or_else(|| found(Bundled::Tesseract));
        let (engine, cache_suffix): (Box<dyn OcrEngine>, _) = match self.ocr_engine {
            OcrChoice::Tesseract => (Box::new(Tesseract::new(program, tessdata)), ".ocr.json"),
            OcrChoice::Vision => (Box::new(engine::AppleVision::new()?), ".vision.ocr.json"),
        };
        Ok(ChosenOcr { engine, cache_suffix })
    }
}

/// Cách ghi ảnh trang của Bản đã che.
#[derive(Args)]
struct ExportArgs {
    /// Kiểu màu của ảnh trang.
    #[arg(long, value_enum, default_value_t = ColorArg::Color)]
    color: ColorArg,
    /// Độ phân giải tối đa (dpi); mặc định độ phân giải gốc. Không phóng to quá ảnh scan.
    #[arg(long, value_parser = clap::value_parser!(u16).range(50..=600))]
    dpi: Option<u16>,
    /// Chất lượng JPEG (1–100) của ảnh màu và xám; ảnh đen trắng không dùng JPEG.
    #[arg(long, default_value_t = ExportOptions::default().jpeg_quality, value_parser = clap::value_parser!(u8).range(1..=100))]
    quality: u8,
}

#[derive(Clone, Copy, ValueEnum)]
enum ColorArg {
    Color,
    Gray,
    /// Đen trắng 1-bit: nhẹ nhất; dấu mộc, chữ ký nhạt có thể thành mảng đen hoặc mất.
    Bw,
}

impl ExportArgs {
    fn options(&self) -> ExportOptions {
        let color = match self.color {
            ColorArg::Color => ColorMode::Color,
            ColorArg::Gray => ColorMode::Gray,
            ColorArg::Bw => ColorMode::BlackWhite,
        };
        ExportOptions { color, max_dpi: self.dpi.map(f32::from), jpeg_quality: self.quality }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Xuất Bản đã che từ một Tài liệu và danh sách Vùng che (JSON).
    Redact {
        input: PathBuf,
        /// File JSON: mảng `{page, x, y, width, height}`, toạ độ điểm PDF, gốc trên-trái.
        #[arg(long)]
        regions: PathBuf,
        /// Mặc định `<tên gốc>_da-che.pdf` cạnh Tài liệu.
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[command(flatten)]
        export: ExportArgs,
    },
    /// OCR mọi trang, in văn bản (từ, khung, độ tin cậy) dạng JSON.
    Ocr {
        input: PathBuf,
        /// In từng dòng đã che chữ (tên, địa chỉ, số) thay cho JSON, dùng kết quả
        /// OCR đã lưu nếu có. Để xem cấu trúc Tài liệu mà không lộ thông tin.
        #[arg(long)]
        masked: bool,
        #[command(flatten)]
        ocr: OcrArgs,
    },
    /// So đề xuất tự động với dữ liệu chuẩn (`<tên>.truth.json` cạnh mỗi Tài
    /// liệu); in độ phủ và độ chính xác theo Nhãn che. Nhận đường dẫn tới
    /// Tài liệu hoặc thư mục; bỏ qua Bản đã che (`*_da-che.pdf`). Kết quả OCR được lưu ở
    /// `<tên>.ocr.json` để lần sau khỏi chạy lại.
    Eval {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// In thêm từng Lần nhắc chuẩn bị sót và từng đề xuất thừa, kèm dòng chứa
        /// nó đã che chữ (như `ocr --masked`), để tìm nguyên nhân mà không lộ
        /// thông tin.
        #[arg(long)]
        missed: bool,
        #[command(flatten)]
        ocr: OcrArgs,
    },
    /// Tìm con dấu đỏ trên mọi trang (như Đề xuất con dấu trong app), in cỡ và
    /// vị trí từng dấu. Nhận đường dẫn tới Tài liệu hoặc thư mục; bỏ qua Bản đã
    /// che. Không in chữ hay ảnh của Tài liệu.
    Seals {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Ghi ảnh mọi trang, khung xanh quanh từng Vùng che đề xuất, vào thư
        /// mục này (`<tên>-tr<số trang>.jpg`) để tự xem đúng sai và chỗ sót.
        #[arg(long)]
        preview: Option<PathBuf>,
    },
    /// Tìm giá trị gốc còn lộ trong Bản đã che (lớp chữ và ảnh). Mã thoát 1
    /// nếu có rò rỉ, 2 nếu có lỗi.
    Verify {
        redacted: PathBuf,
        /// Dữ liệu chuẩn (`.truth.json`: giá trị gốc và chữ của mọi Lần nhắc) hoặc
        /// file văn bản, mỗi dòng một giá trị gốc.
        #[arg(long)]
        values: PathBuf,
        #[command(flatten)]
        ocr: OcrArgs,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Lỗi: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    let engine = Engine::new(&cli.pdfium_dir.unwrap_or_else(|| locate(Bundled::Pdfium, Some(&exe_dir()))))
        .context("không nạp được PDFium (đặt PDFIUM_LIB_DIR hoặc --pdfium-dir)")?;

    match cli.command {
        Command::Redact { input, regions, output, export } => {
            let document = load(&engine, &input)?;
            let regions: Vec<RedactionRegion> =
                serde_json::from_slice(&read(&regions)?).context("file Vùng che không hợp lệ")?;
            let plan = RedactionPlan::from_regions(&regions);
            let out = engine.redact_with_options(&document, &plan, &export.options(), &|_, _| {})?;
            let path = output.unwrap_or_else(|| engine::redacted_output_path(&input));
            std::fs::write(&path, out).with_context(|| format!("ghi {}", path.display()))?;
            println!("{}", path.display());
        }
        Command::Ocr { input, masked: true, ocr } => {
            let text = eval::ocr_cached(&engine, &ocr.chosen()?, &input)?;
            masked::print(&text.normalized());
        }
        Command::Ocr { input, masked: false, ocr } => {
            let progress = |done, total| eprintln!("OCR {done}/{total}");
            let text = engine.ocr_document(&load(&engine, &input)?, ocr.chosen()?.engine(), &progress, &Default::default())?;
            println!("{}", serde_json::to_string_pretty(&text)?);
        }
        Command::Eval { paths, missed, ocr } => eval::run(&engine, &ocr.chosen()?, &paths, missed)?,
        Command::Seals { paths, preview } => seals::run(&engine, &paths, preview.as_deref())?,
        Command::Verify { redacted, values, ocr } => {
            let values = read_values(&values)?;
            let leaks = engine.find_leaks(&load(&engine, &redacted)?, &values, ocr.chosen()?.engine())?;
            if leaks.is_empty() {
                println!("Không thấy rò rỉ ({} giá trị).", values.len());
                return Ok(ExitCode::SUCCESS);
            }
            println!("Có {} chỗ rò rỉ:", leaks.len());
            for l in &leaks {
                let place = match l.place {
                    LeakPlace::TextLayer => "lớp chữ",
                    LeakPlace::Image => "ảnh",
                };
                println!("  trang {:>3} | {:<7} | {} | thấy: {}", l.page + 1, place, l.value, l.found);
            }
            return Ok(ExitCode::from(1));
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Giá trị gốc: từ dữ liệu chuẩn (`.json`) hoặc mỗi dòng một giá trị.
fn read_values(path: &Path) -> anyhow::Result<Vec<String>> {
    let bytes = read(path)?;
    let mut values: Vec<String> = if path.extension().is_some_and(|e| e == "json") {
        GroundTruth::from_json(&bytes)?.values()
    } else {
        String::from_utf8_lossy(&bytes).lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
    };
    values.sort();
    values.dedup();
    Ok(values)
}

fn read(path: &Path) -> anyhow::Result<Vec<u8>> {
    std::fs::read(path).with_context(|| format!("đọc {}", path.display()))
}

/// Nạp một PDF (Tài liệu hoặc Bản đã che).
/// Các Tài liệu (PDF, trừ Bản đã che) trong các file/thư mục, theo tên.
pub(crate) fn documents(paths: &[PathBuf]) -> anyhow::Result<Vec<PathBuf>> {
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

pub(crate) fn load(engine: &Engine, path: &Path) -> anyhow::Result<engine::Document> {
    engine.load(read(path)?).with_context(|| format!("không đọc được PDF {}", path.display()))
}

/// Thư mục chứa file chạy: nơi đặt PDFium, Tesseract và tessdata đi kèm CLI.
fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}
