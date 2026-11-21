# Không dùng phụ thuộc copyleft; Tesseract là engine OCR mặc định

Phần mềm được đóng gói và phân phối cho người khác nên không dùng phụ thuộc AGPL/GPL: MuPDF (AGPL), PhoBERT-base-v2 (AGPL), VnCoreNLP và `underthesea_core` (GPL). Dùng pdfium-render để dựng trang, Tesseract `vie` (Apache-2.0) làm OCR mặc định trên mọi hệ điều hành, Apple Vision là tuỳ chọn trên macOS. PaddleOCR bị loại vì bảng ký tự không đủ nguyên âm có dấu tiếng Việt. Chi tiết xem `docs/research/offline-vietnamese-ocr-ner.md`.
