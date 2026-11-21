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

CLI (đặt `PDFIUM_LIB_DIR=vendor/pdfium/lib`, `TESSDATA_DIR=vendor/tessdata`):

- `cargo run -p hoso -- ocr <tai-lieu.pdf>`: văn bản OCR (từ, khung, độ tin cậy) dạng JSON.
- `cargo run -p hoso -- redact <tai-lieu.pdf> --regions vung.json`: Vùng che là mảng `{page, x, y, width, height}`, điểm PDF, gốc trên-trái.

Font Nhãn: Noto Sans Bold (SIL OFL 1.1, `engine/assets/fonts/OFL.txt`).
