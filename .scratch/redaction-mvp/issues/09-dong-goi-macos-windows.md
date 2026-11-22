# 09: Đóng gói macOS và Windows

**What to build:** Tạo bộ cài `.dmg` cho macOS (Apple Silicon và Intel) và `.msi` cho Windows 10/11 x64, kèm sẵn Tesseract, `vie.traineddata` và PDFium; người dùng không phải cài thêm gì. App chạy **hoàn toàn offline**. Không làm Linux, không có tự cập nhật. MVP chưa ký số, nên kèm hướng dẫn tiếng Việt cách mở app lần đầu khi gặp cảnh báo Gatekeeper/SmartScreen.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Cài trên máy sạch (không có Tesseract hay Rust) rồi mở, OCR và xuất được
- [ ] Kiểm tra không có request mạng nào trong suốt quá trình dùng
- [ ] Bộ cài dưới ~500MB
- [ ] Tài liệu ~200 trang (tự tạo, không dùng dữ liệu thật) mở, OCR và xuất được trên bản đã đóng gói, không treo hay hết bộ nhớ (chuyển từ ticket 07 đã bỏ)
- [ ] Có hướng dẫn mở app chưa ký số cho cả hai hệ điều hành
- [ ] Gom việc tìm thư viện PDFium (biến môi trường, thư mục resource khi đóng gói, `vendor/` khi dev) về một chỗ dùng chung cho app, CLI và test (để lại từ review ticket 01)
