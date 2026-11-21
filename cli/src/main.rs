//! `hoso`: công cụ dòng lệnh cho engine, dùng để test và chạy bộ đo.

use std::path::{Path, PathBuf};

use anyhow::Context;
use clap::{Parser, Subcommand};
use engine::{Engine, RedactionPlan, RedactionRegion, Tesseract};

#[derive(Parser)]
#[command(name = "hoso", about = "Che thông tin cá nhân trên Tài liệu PDF scan")]
struct Cli {
    /// Thư mục chứa thư viện PDFium.
    #[arg(long, env = "PDFIUM_LIB_DIR", global = true)]
    pdfium_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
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
    },
    /// OCR mọi trang, in văn bản (từ, khung, độ tin cậy) dạng JSON.
    Ocr {
        input: PathBuf,
        /// File chạy Tesseract.
        #[arg(long, env = "TESSERACT_PATH", default_value = "tesseract")]
        tesseract: PathBuf,
        /// Thư mục chứa `vie.traineddata` (mặc định: `tessdata/` cạnh file chạy).
        #[arg(long, env = "TESSDATA_DIR")]
        tessdata_dir: Option<PathBuf>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let engine = Engine::new(&cli.pdfium_dir.unwrap_or_else(exe_dir))
        .context("không nạp được PDFium (đặt PDFIUM_LIB_DIR hoặc --pdfium-dir)")?;

    match cli.command {
        Command::Redact { input, regions, output } => {
            let pdf = read(&input)?;
            let regions: Vec<RedactionRegion> =
                serde_json::from_slice(&read(&regions)?).context("file Vùng che không hợp lệ")?;
            let out = engine.redact(&pdf, &RedactionPlan::from_regions(&regions))?;
            let path = output.unwrap_or_else(|| engine::redacted_output_path(&input));
            std::fs::write(&path, out).with_context(|| format!("ghi {}", path.display()))?;
            println!("{}", path.display());
        }
        Command::Ocr { input, tesseract, tessdata_dir } => {
            let ocr = Tesseract::new(tesseract, tessdata_dir.unwrap_or_else(|| exe_dir().join("tessdata")));
            let progress = |done, total| eprintln!("OCR {done}/{total}");
            let text = engine.ocr_document(&read(&input)?, &ocr, &progress, &Default::default())?;
            println!("{}", serde_json::to_string_pretty(&text)?);
        }
    }
    Ok(())
}

fn read(path: &Path) -> anyhow::Result<Vec<u8>> {
    std::fs::read(path).with_context(|| format!("đọc {}", path.display()))
}

/// Thư mục chứa file chạy: nơi đặt PDFium và tessdata khi đóng gói.
fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}
