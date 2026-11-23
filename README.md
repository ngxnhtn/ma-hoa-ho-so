# Ẩn danh hồ sơ

Phần mềm offline che thông tin cá nhân trên bản án, cáo trạng PDF scan. Xem `GLOSSARY.md`, `docs/adr/`, `.scratch/redaction-mvp/spec.md`.

## Dev

Cần Tesseract 5 trên PATH (macOS: `brew install tesseract`).

```sh
scripts/fetch-pdfium.sh          # một lần: PDFium vào vendor/
scripts/fetch-tessdata.sh        # một lần: vie.traineddata (bản best) vào vendor/tessdata
cargo test                       # engine + cli
cd app && pnpm install && pnpm tauri dev
```

CLI (bản dev tự tìm `vendor/`; bản `--release` cần đặt `PDFIUM_LIB_DIR=vendor/pdfium/lib`, `TESSDATA_DIR=vendor/tessdata`, `TESSERACT_PATH=$(which tesseract)`):

- `cargo run -p hoso -- ocr <tai-lieu.pdf>`: văn bản OCR (từ, khung, độ tin cậy) dạng JSON.
- `cargo run -p hoso -- redact <tai-lieu.pdf> --regions vung.json`: Vùng che là mảng `{page, x, y, width, height}`, điểm PDF, gốc trên-trái. Mẫu xuất: `--color color|gray|bw`, `--dpi <50–600>` (tối đa, không phóng to quá bản scan), `--quality <1–100>` (JPEG); mặc định màu, độ phân giải gốc, JPEG 85.

Font Nhãn: Noto Sans Bold (SIL OFL 1.1, `engine/assets/fonts/OFL.txt`).

## Đóng gói

Bộ cài macOS (Apple Silicon, `.dmg`) và Windows (x64, `setup.exe` của NSIS: MSI không lưu được tên app tiếng Việt) kèm sẵn PDFium, Tesseract và `vie.traineddata`. Bản phát hành build bằng GitHub Actions (`.github/workflows/dong-goi.yml`: chạy tay, hoặc gắn tag `v*`): build trên macOS 15 (runner cũ nhất GitHub còn hỗ trợ) để app chạy được từ macOS 15. Build thử trên máy:

```sh
python3 scripts/stage-macos.py   # gom PDFium, Tesseract (Homebrew) + thư viện, tessdata vào app/src-tauri/bundled/
cd app && pnpm tauri build --bundles app,dmg --config src-tauri/tauri.bundle.conf.json
cd .. && scripts/check-bundle-macos.sh --run   # đủ thứ đi kèm, không trỏ ra Homebrew, OCR được, không mở kết nối mạng
```

Windows: `scripts/build-tesseract-windows.ps1` (build Tesseract bằng vcpkg, không kèm thư viện GPL hay thư viện mạng; cần Visual Studio), `scripts/stage-windows.ps1`, `pnpm tauri build --bundles nsis --config src-tauri/tauri.bundle.conf.json`, `scripts/check-bundle-windows.ps1`.

Bản phát hành chỉ tìm PDFium, Tesseract trong app (hoặc theo biến `PDFIUM_LIB_DIR`, `TESSERACT_PATH`, `TESSDATA_DIR`); `vendor/` và Tesseract trên PATH chỉ dùng khi dev. CLI và `cargo test --release` cần đặt cả ba biến.

Tài liệu giả để thử: `cargo run --release -p engine --example sample_pdf -- 200 mau.pdf`. Hướng dẫn cài cho người dùng: `docs/huong-dan-cai-dat.md`.
