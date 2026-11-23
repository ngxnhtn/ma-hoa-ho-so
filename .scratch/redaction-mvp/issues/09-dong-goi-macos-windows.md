# 09: Đóng gói macOS và Windows

**What to build:** Tạo bộ cài `.dmg` cho macOS (Apple Silicon; bản Intel đã bỏ) và `.msi` cho Windows 10/11 x64, kèm sẵn Tesseract, `vie.traineddata` và PDFium; người dùng không phải cài thêm gì. App chạy **hoàn toàn offline**. Không làm Linux, không có tự cập nhật. MVP chưa ký số, nên kèm hướng dẫn tiếng Việt cách mở app lần đầu khi gặp cảnh báo Gatekeeper/SmartScreen.

**Blocked by:** 02

**Status:** in-progress

- [ ] Cài trên máy sạch (không có Tesseract hay Rust) rồi mở, OCR và xuất được
- [ ] Kiểm tra không có request mạng nào trong suốt quá trình dùng
- [x] Bộ cài dưới ~500MB
- [ ] Tài liệu ~200 trang (tự tạo, không dùng dữ liệu thật) mở, OCR và xuất được trên bản đã đóng gói, không treo hay hết bộ nhớ (chuyển từ ticket 07 đã bỏ)
- [x] Có hướng dẫn mở app chưa ký số cho cả hai hệ điều hành
- [x] Gom việc tìm thư viện PDFium (biến môi trường, thư mục resource khi đóng gói, `vendor/` khi dev) về một chỗ dùng chung cho app, CLI và test (để lại từ review ticket 01)

## Comments

- 2026-11-23, quyết định trước khi làm: build bằng GitHub Actions trên repo riêng tư (macOS và Windows); không làm bản Intel; kèm luôn chương trình Tesseract cùng thư viện của nó; chưa ký số (macOS ký ad-hoc) và có hướng dẫn tiếng Việt; test tự động ở chỗ tìm thứ đi kèm, còn lại kiểm tra bằng script và kiểm tra tay.
- Cách làm:
  - `engine::locate` tìm PDFium, Tesseract, tessdata cho app, CLI và test theo thứ tự: biến môi trường, thư mục `bundled/` trong resource của app, rồi `vendor/` và PATH (chỉ khi dev; bản release không bao giờ tìm ngoài app).
  - `scripts/stage-macos.py`, `scripts/stage-windows.ps1` gom thứ đi kèm vào `app/src-tauri/bundled/`: PDFium, `vie.traineddata`, Tesseract cùng đúng những thư viện nó nạp (macOS: sửa đường dẫn thư viện về cạnh chương trình rồi ký lại ad-hoc; Windows: đọc bảng import của file exe, dll). Kèm giấy phép của từng thứ và `THIRD-PARTY-NOTICES.txt` cho mọi thư viện Rust, JS (`scripts/third-party-notices.py`).
  - PDFium (chromium/8165), tessdata (commit cố định) và Tesseract của choco đều chốt phiên bản; file tải về được kiểm tra mã băm SHA-256.
  - `tauri.bundle.conf.json` chỉ dùng khi đóng gói; bản dev không đổi.
  - Workflow `.github/workflows/dong-goi.yml` chạy khi bấm tay hoặc khi gắn tag `v*`: chạy hết test, gom, đóng gói, kiểm tra bộ cài, tải bộ cài lên làm artifact.
  - Kiểm tra bộ cài: `scripts/check-bundle-macos.sh` (không còn tham chiếu tới Homebrew, chữ ký hợp lệ, dưới 500MB, OCR được 2 trang mẫu bằng chính thứ đi kèm, không có thư viện mạng; `--run` mở app 15 giây xem có sập không, có mở kết nối mạng không) và `scripts/check-bundle-windows.ps1` (gỡ Tesseract trên máy build, cài thật `.msi` không hỏi, OCR 2 trang mẫu bằng thứ đã cài).
  - Hướng dẫn cài: `docs/huong-dan-cai-dat.md`.
- Số đo (Apple M1, bản build trên máy):
  - App 47 MB, `.dmg` 24 MB; thứ đi kèm 29 MB.
  - Tài liệu giả 200 trang A4 300dpi (`cargo run --release -p engine --example sample_pdf`), CLI bản release dùng thứ đi kèm app: OCR 722 giây (3,6 giây/trang), bộ nhớ cao nhất 409 MB, đọc đủ 200 trang; xuất Bản đã che 35 giây, 307 MB, file ra 146 MB.
- Vấn đề gặp khi làm:
  - App đóng gói sập ngay khi mở: hardened runtime không cho nạp PDFium vì PDFium mang chữ ký của nhóm khác. Tắt hardened runtime (chưa ký số thì không cần), ký lại PDFium ad-hoc khi gom; `check-bundle-macos.sh --run` giờ bắt được lỗi này.
  - Thư viện Homebrew trên máy dev đòi macOS 26, nên bộ cài phát hành phải build trên CI. Runner `macos-14` đã bị GitHub bỏ: build trên `macos-15`, app cần macOS 15 trở lên.
  - Test hỏng trên CI (lộ ra do máy ít nhân hơn): PDFium chỉ nạp được một lần mỗi tiến trình, Engine tạo sau hỏng với `PdfiumLibraryBindingsAlreadyInitialized`. Giờ Engine tạo sau dùng lại bản đã nạp; có test.
- Sửa theo review:
  - Windows chép đúng những DLL `tesseract.exe` nạp thay vì cả thư mục cài, dừng nếu có thư viện chỉ GPL (ADR-0002). Thư viện LGPL đi kèm dạng DLL riêng, kèm giấy phép.
  - Giấy phép còn thiếu: leptonica (Homebrew không kèm văn bản), `vie.traineddata` (Apache-2.0), thư viện Rust, JS.
  - Trên Windows, Tesseract chạy không mở cửa sổ console (mỗi trang một tiến trình).
  - Test tìm thứ đi kèm dựng đúng thư mục PDFium khi dev trên Windows.
  - Kiểm tra bộ cài Windows gỡ Tesseract đã cài và dọn PATH, để thiếu DLL thì lộ ra.
  - Hướng dẫn: các bước "Vẫn mở" theo macOS 15.
- Còn kiểm tra tay:
  - Cài `.dmg`, `.msi` từ CI trên máy sạch, mở, OCR và xuất một Tài liệu.
  - Theo dõi mạng suốt lúc dùng (nettop, Little Snitch trên macOS; Resource Monitor trên Windows): script chỉ xem tiến trình chính của app lúc để yên, không xem tiến trình mạng riêng của WebKit hay lúc OCR, xuất.
  - Tài liệu 200 trang trên giao diện app (đã chạy được bằng CLI với cùng thứ đi kèm).
- Cố ý giữ: Tài liệu giả 200 trang dùng ảnh JPEG thường, không phải MRC như bản scan thật (đường MRC đã có test riêng ở ticket 01).
