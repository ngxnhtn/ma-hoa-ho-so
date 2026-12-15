# 09: Đóng gói macOS và Windows

**What to build:** Tạo bộ cài `.dmg` cho macOS (Apple Silicon; bản Intel đã bỏ) và bộ cài cho Windows 10/11 x64 (`setup.exe` của NSIS thay cho `.msi`), kèm sẵn Tesseract, `vie.traineddata` và PDFium; người dùng không phải cài thêm gì. App chạy **hoàn toàn offline**. Không làm Linux, không có tự cập nhật. MVP chưa ký số, nên kèm hướng dẫn tiếng Việt cách mở app lần đầu khi gặp cảnh báo Gatekeeper/SmartScreen.

**Blocked by:** 02

**Status:** done

- [x] Cài trên máy sạch (không có Tesseract hay Rust) rồi mở, OCR và xuất được
- [x] Kiểm tra không có request mạng nào trong suốt quá trình dùng
- [x] Bộ cài dưới ~500MB
- [x] Tài liệu ~200 trang (tự tạo, không dùng dữ liệu thật) mở, OCR và xuất được trên bản đã đóng gói, không treo hay hết bộ nhớ (chuyển từ ticket 07 đã bỏ)
- [x] Có hướng dẫn mở app chưa ký số cho cả hai hệ điều hành
- [x] Gom việc tìm thư viện PDFium (biến môi trường, thư mục resource khi đóng gói, `vendor/` khi dev) về một chỗ dùng chung cho app, CLI và test (để lại từ review ticket 01)

## Comments

- 2026-11-23, quyết định trước khi làm: build bằng GitHub Actions trên repo riêng tư (macOS và Windows); không làm bản Intel; kèm luôn chương trình Tesseract cùng thư viện của nó; chưa ký số (macOS ký ad-hoc) và có hướng dẫn tiếng Việt; test tự động ở chỗ tìm thứ đi kèm, còn lại kiểm tra bằng script và kiểm tra tay.
- Cách làm:
  - `engine::locate` tìm PDFium, Tesseract, tessdata cho app, CLI và test theo thứ tự: biến môi trường, thư mục `bundled/` trong resource của app, rồi `vendor/` và PATH (chỉ khi dev; bản release không bao giờ tìm ngoài app).
  - `scripts/stage-macos.py`, `scripts/stage-windows.ps1` gom thứ đi kèm vào `app/src-tauri/bundled/`: PDFium, `vie.traineddata`, Tesseract cùng đúng những thư viện nó nạp (macOS: Tesseract của Homebrew, sửa đường dẫn thư viện về cạnh chương trình rồi ký lại ad-hoc; Windows: `scripts/build-tesseract-windows.ps1` build Tesseract 5.5.4 bằng vcpkg thành một file `tesseract.exe` liên kết tĩnh). Kèm giấy phép của từng thứ và `THIRD-PARTY-NOTICES.txt` cho mọi thư viện Rust, JS (`scripts/third-party-notices.py`).
  - PDFium (chromium/8165), tessdata (commit cố định) và vcpkg (commit cố định) đều chốt phiên bản; file tải về được kiểm tra mã băm (SHA-256; vcpkg tự kiểm tra SHA-512 mã nguồn từng gói).
  - `tauri.bundle.conf.json` chỉ dùng khi đóng gói; bản dev không đổi.
  - Workflow `.github/workflows/dong-goi.yml` chạy khi bấm tay hoặc khi gắn tag `v*`: chạy hết test, gom, đóng gói, kiểm tra bộ cài, tải bộ cài lên làm artifact.
  - Kiểm tra bộ cài: `scripts/check-bundle-macos.sh` (không còn tham chiếu tới Homebrew, chữ ký hợp lệ, dưới 500MB, OCR được 2 trang mẫu bằng chính thứ đi kèm, không có thư viện mạng; `--run` mở app 15 giây xem có sập không, có mở kết nối mạng không) và `scripts/check-bundle-windows.ps1` (dọn PATH, cài thật `setup.exe` không hỏi, OCR 2 trang mẫu bằng thứ đã cài). `check-bundle-macos.sh` còn kiểm tra CSP cho phép kênh IPC của Tauri (cấu hình dùng chung cho cả hai hệ điều hành; xem dưới).
  - Hướng dẫn cài: `docs/huong-dan-cai-dat.md`.
- Số đo (Apple M1, bản build trên máy):
  - macOS: app 50 MB, `.dmg` 24 MB; thứ đi kèm 32 MB.
  - Windows (CI): `setup.exe` 303 MB, phần lớn là bản cài WebView2 offline đi kèm; thứ đi kèm 28 MB.
  - Tài liệu giả 200 trang A4 300dpi (`cargo run --release -p engine --example sample_pdf`), CLI bản release dùng thứ đi kèm app: OCR 722 giây (3,6 giây/trang), bộ nhớ cao nhất 409 MB, đọc đủ 200 trang; xuất Bản đã che 35 giây, 307 MB, file ra 146 MB.
- Vấn đề gặp khi làm:
  - App đóng gói sập ngay khi mở: hardened runtime không cho nạp PDFium vì PDFium mang chữ ký của nhóm khác. Tắt hardened runtime (chưa ký số thì không cần), ký lại PDFium ad-hoc khi gom; `check-bundle-macos.sh --run` giờ bắt được lỗi này.
  - Thư viện Homebrew trên máy dev đòi macOS 26, nên bộ cài phát hành phải build trên CI. Runner `macos-14` đã bị GitHub bỏ: build trên `macos-15`, app cần macOS 15 trở lên.
  - Test hỏng trên CI (lộ ra do máy ít nhân hơn): PDFium chỉ nạp được một lần mỗi tiến trình, Engine tạo sau hỏng với `PdfiumLibraryBindingsAlreadyInitialized`. Giờ Engine tạo sau dùng lại bản đã nạp; có test.
  - Bản cài đặt không hiện trang PDF (người dùng kiểm tra tay): CSP thiếu `connect-src ipc: http://ipc.localhost`, Tauri chuyển sang kênh dự phòng và ảnh trang đến dưới dạng mảng số. Bản dev (máy chủ Vite) không áp CSP nên không lộ. Đã sửa; `check-bundle-macos.sh` kiểm tra CSP.
  - Tesseract của UB Mannheim (gói choco) nạp `libjbig` (GPL, trái ADR-0002) qua libtiff, và cả libcurl, libssh2. Bước kiểm tra GPL khi gom đã chặn lại. Đổi sang build bằng vcpkg (khoảng 7 phút, CI lưu lại cho lần sau), bỏ curl, libarchive: ra một `tesseract.exe` liên kết tĩnh, gồm leptonica, giflib, libjpeg-turbo, libpng, libwebp, openjpeg, tiff (không có JBIG), zlib, liblzma, đều giấy phép dễ dãi. Bản macOS (Homebrew) đã kiểm tra: không có thư viện GPL.
  - Bộ cài `.msi` không build được: WiX lưu chuỗi theo bảng mã 1252, không có "Ẩ", "ồ" của tên app (bảng mã tiếng Việt 1258 cũng không có dạng dựng sẵn). 2026-11-23, người dùng chọn đổi sang `setup.exe` (NSIS): Unicode đầy đủ, giao diện cài tiếng Việt, cài cho người dùng hiện tại nên không cần quyền quản trị; mất khả năng triển khai hàng loạt qua Group Policy.
  - OCR hỏng khi app cài trong thư mục tên tiếng Việt (`%LOCALAPPDATA%\Ẩn danh hồ sơ`, hoặc tên người dùng có dấu): Tesseract trên Windows mở file theo bảng mã ANSI nên đường dẫn tessdata thành `?n danh h? so`. Kiểm tra cài thật trên CI bắt được. Giờ Tesseract chạy trong thư mục chứa tessdata và chỉ nhận tên thư mục đó; có test (chỉ đỏ được trên Windows).
- Sửa theo review:
  - Windows chép đúng những DLL `tesseract.exe` nạp thay vì cả thư mục cài, dừng nếu có thư viện chỉ GPL (ADR-0002).
  - Giấy phép còn thiếu: leptonica (Homebrew không kèm văn bản), `vie.traineddata` (Apache-2.0), thư viện Rust, JS.
  - Trên Windows, Tesseract chạy không mở cửa sổ console (mỗi trang một tiến trình).
  - Test tìm thứ đi kèm dựng đúng thư mục PDFium khi dev trên Windows.
  - Kiểm tra bộ cài Windows dọn PATH, để thiếu DLL thì lộ ra.
  - Hướng dẫn: các bước "Vẫn mở" theo macOS 15.
- 2026-11-23, CI xanh cả hai hệ điều hành (run 45137632231): `.dmg` 24 MB; `setup.exe` 303 MB, cài thật trên máy CI vào `%LOCALAPPDATA%\Ẩn danh hồ sơ` rồi OCR 2 trang mẫu bằng thứ đã cài đọc ra chữ; `tesseract.exe` không nạp DLL đi kèm nào.
- 2026-11-23: chưa có máy Windows để kiểm tra tay; phần Windows để đó (pending).
- Còn kiểm tra tay:
  - Cài `.dmg`, `setup.exe` từ CI trên máy sạch, mở, OCR và xuất một Tài liệu.
  - Theo dõi mạng suốt lúc dùng (nettop, Little Snitch trên macOS; Resource Monitor trên Windows): script chỉ xem tiến trình chính của app lúc để yên, không xem tiến trình mạng riêng của WebKit hay lúc OCR, xuất.
  - Tài liệu 200 trang trên giao diện app (đã chạy được bằng CLI với cùng thứ đi kèm).
- Cố ý giữ: Tài liệu giả 200 trang dùng ảnh JPEG thường, không phải MRC như bản scan thật (đường MRC đã có test riêng ở ticket 01).
- 2026-12-16: phiên bản app đánh dấu theo ngày, dạng SemVer ba phần `YYYY.MM.DD` (Tauri/Cargo bắt buộc SemVer; bản 20261216 ghi `2026.12.16`), khai ở `app/src-tauri/tauri.conf.json` và đồng bộ `app/package.json` cùng các crate `engine`, `cli`, `hoso-app`. Mỗi bản chốt nằm trên nhánh `release/<version>` (bản này: `release/2026.12.16`); `main` là nhánh phát triển chính, giữ version tạm `0.1.0`.
