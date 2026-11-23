//! OCR: nhận dạng chữ trên ảnh trang. Engine OCR thay được qua [`OcrEngine`].

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use image::GrayImage;
use unicode_normalization::UnicodeNormalization;

use crate::{Error, Rect, Result, Word};

pub trait OcrEngine: Sync {
    /// Các từ trên ảnh theo thứ tự đọc, toạ độ tính bằng điểm PDF (ảnh dựng ở `dpi`).
    fn recognize(&self, image: &GrayImage, dpi: f32) -> Result<Vec<Word>>;

    /// Chuỗi nhận dạng engine và dữ liệu của nó: đổi khi kết quả OCR có thể đổi,
    /// để không dùng lại kết quả OCR đã lưu của phiên bản cũ.
    fn fingerprint(&self) -> String;
}

/// Tesseract chạy như một tiến trình riêng: ảnh vào qua stdin, TSV ra qua
/// stdout, không ghi file tạm nào chứa thông tin của Tài liệu.
pub struct Tesseract {
    program: PathBuf,
    tessdata_dir: PathBuf,
}

const LANGUAGE: &str = "vie";

impl Tesseract {
    pub fn new(program: PathBuf, tessdata_dir: PathBuf) -> Self {
        // Tesseract chạy trong thư mục khác (xem `recognize`): đường dẫn tương đối
        // tính từ thư mục hiện tại của app. Tên trần ("tesseract") vẫn tìm theo PATH.
        let absolute = |path: PathBuf| std::path::absolute(&path).unwrap_or(path);
        let program = if program.components().count() > 1 { absolute(program) } else { program };
        Self { program, tessdata_dir: absolute(tessdata_dir) }
    }

    /// Lệnh chạy Tesseract. Trên Windows không mở cửa sổ console: app là ứng
    /// dụng có giao diện, mỗi trang OCR một tiến trình sẽ làm cửa sổ đen nháy lên.
    fn command(&self) -> Command {
        #[allow(unused_mut)]
        let mut command = Command::new(&self.program);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        command
    }
}

impl OcrEngine for Tesseract {
    fn recognize(&self, image: &GrayImage, dpi: f32) -> Result<Vec<Word>> {
        // Tesseract trên Windows mở file theo bảng mã ANSI: đường dẫn có chữ tiếng
        // Việt (app cài trong "Ẩn danh hồ sơ", tên người dùng có dấu) thành "?" và
        // không mở được. Nên chạy Tesseract ngay trong thư mục chứa tessdata và
        // chỉ đưa tên thư mục đó; thư mục hiện tại thì Windows giữ đúng Unicode.
        let (workdir, tessdata) = match (self.tessdata_dir.parent(), self.tessdata_dir.file_name()) {
            (Some(parent), Some(name)) => (parent, name),
            _ => (Path::new("."), self.tessdata_dir.as_os_str()),
        };
        let mut child = self.command()
            .current_dir(workdir)
            .args(["stdin", "stdout", "-l", LANGUAGE, "--dpi"])
            .arg(format!("{}", dpi.round()))
            .arg("--tessdata-dir")
            .arg(tessdata)
            .args(["-c", "tessedit_create_tsv=1"])
            // Song song theo trang, không song song trong một trang.
            .env("OMP_THREAD_LIMIT", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Error::Ocr(format!("không chạy được Tesseract ({}): {e}", self.program.display())))?;

        let pgm = pgm(image);
        let mut stdin = child.stdin.take().expect("stdin đã được pipe");
        let writer = std::thread::spawn(move || stdin.write_all(&pgm));
        let out = child.wait_with_output().map_err(|e| Error::Ocr(format!("Tesseract: {e}")))?;
        // Lỗi ghi stdin (Tesseract thoát sớm) đã thể hiện qua mã thoát bên dưới.
        let _ = writer.join();

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(Error::Ocr(format!("Tesseract thất bại ({}): {}", out.status, stderr.trim())));
        }
        Ok(parse_tsv(&String::from_utf8_lossy(&out.stdout), dpi))
    }

    fn fingerprint(&self) -> String {
        let version = self.command()
            .arg("--version")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).lines().next().unwrap_or_default().to_string())
            .unwrap_or_default();
        let data = std::fs::metadata(self.tessdata_dir.join(format!("{LANGUAGE}.traineddata")))
            .map(|m| {
                let modified = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
                format!("{}:{}", m.len(), modified.map_or(0, |d| d.as_secs()))
            })
            .unwrap_or_default();
        format!("tesseract|{version}|{LANGUAGE}:{data}")
    }
}

/// Ảnh xám dạng PGM nhị phân: không cần nén, Tesseract đọc thẳng.
fn pgm(image: &GrayImage) -> Vec<u8> {
    let mut out = format!("P5\n{} {}\n255\n", image.width(), image.height()).into_bytes();
    out.extend_from_slice(image.as_raw());
    out
}

/// Đọc TSV của Tesseract: lấy các dòng cấp từ (level 5), đổi pixel sang điểm.
fn parse_tsv(tsv: &str, dpi: f32) -> Vec<Word> {
    let pt_per_px = 72.0 / dpi;
    let mut lines: HashMap<(u32, u32, u32), u32> = HashMap::new();
    let mut words = Vec::new();
    for row in tsv.lines().skip(1) {
        let f: Vec<&str> = row.split('\t').collect();
        if f.len() < 12 || f[0] != "5" {
            continue;
        }
        let text: String = f[11].trim().nfc().collect();
        if text.is_empty() {
            continue;
        }
        let num = |i: usize| f[i].parse::<f32>().unwrap_or(0.0);
        let key = (num(2) as u32, num(3) as u32, num(4) as u32);
        let next = lines.len() as u32;
        let line = *lines.entry(key).or_insert(next);
        words.push(Word {
            text,
            bbox: Rect {
                x: num(6) * pt_per_px,
                y: num(7) * pt_per_px,
                width: num(8) * pt_per_px,
                height: num(9) * pt_per_px,
            },
            confidence: num(10),
            line,
        });
    }
    words
}
