# Ẩn danh hồ sơ

Phần mềm offline che thông tin cá nhân trên bản án, cáo trạng PDF scan. Xem `GLOSSARY.md`, `docs/adr/`, `.scratch/redaction-mvp/spec.md`.

## Dev

```sh
scripts/fetch-pdfium.sh          # một lần: PDFium vào vendor/
cargo test                       # engine + cli
cd app && pnpm install && pnpm tauri dev
```

CLI: `cargo run -p hoso -- redact <tai-lieu.pdf> --regions vung.json` (Vùng che: mảng `{page, x, y, width, height}`, điểm PDF, gốc trên-trái).
