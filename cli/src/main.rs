//! `hoso`: công cụ dòng lệnh cho engine, dùng để test và chạy bộ đo.

use std::path::{Path, PathBuf};

use anyhow::Context;
use clap::{Parser, Subcommand};
use engine::{Engine, RedactionRegion};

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
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let engine = Engine::new(&cli.pdfium_dir.unwrap_or_else(default_pdfium_dir))
        .context("không nạp được PDFium (đặt PDFIUM_LIB_DIR hoặc --pdfium-dir)")?;

    match cli.command {
        Command::Redact { input, regions, output } => {
            let pdf = std::fs::read(&input).with_context(|| format!("đọc {}", input.display()))?;
            let regions: Vec<RedactionRegion> = serde_json::from_slice(
                &std::fs::read(&regions).with_context(|| format!("đọc {}", regions.display()))?,
            )
            .context("file Vùng che không hợp lệ")?;
            let out = engine.redact(&pdf, &regions)?;
            let path = output.unwrap_or_else(|| engine::redacted_output_path(&input));
            std::fs::write(&path, out).with_context(|| format!("ghi {}", path.display()))?;
            println!("{}", path.display());
        }
    }
    Ok(())
}

/// PDFium nằm cạnh file chạy (khi đóng gói).
fn default_pdfium_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}
