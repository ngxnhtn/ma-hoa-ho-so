# Spec: Redaction MVP

Phần mềm desktop **hoàn toàn offline** (macOS + Windows) che thông tin cá nhân trên bản án, cáo trạng tiếng Việt dạng PDF scan, thay bằng Tên nhãn nhất quán. Thuật ngữ theo `GLOSSARY.md`. Quyết định kiến trúc: `docs/adr/`. Tra cứu công nghệ: `docs/research/offline-vietnamese-ocr-ner.md`.

## Đầu vào
- PDF từ máy scan, giả định 300dpi; đa số từ máy Canon iR-ADV (PDF dạng MRC: nền JPEG + nhiều mask CCITT). Không xử lý riêng ảnh chụp điện thoại hay bản scan kém (bỏ ticket 07).
- Bộ mẫu thật ở `pdfs/` (6 file, 6–8 trang). **Không commit** (`.gitignore`), snapshot test cũng chỉ lưu cục bộ.
- Phải chịu được tài liệu tới ~200 trang.

## Hồ sơ, Tài liệu và tab (ADR-0003)
- Một Hồ sơ gồm nhiều Tài liệu (thường là các giấy tờ của một vụ án) dùng chung Thực thể và Tên nhãn; mỗi Tài liệu thuộc đúng một Hồ sơ. Che đồng loạt, Xoá hết chỗ che, Cách che Người và Hoàn tác áp cho cả Hồ sơ; Đề xuất chạy trên từng Tài liệu.
- Bật app là màn danh sách Hồ sơ (tạo, đổi tên, xoá). Mỗi lúc mở một Hồ sơ, mỗi Tài liệu một tab theo thứ tự thêm vào. Thêm nhiều Tài liệu cùng lúc (chọn nhiều file, kéo thả vào cửa sổ); OCR lần lượt theo hàng đợi, tab nào xong thì Duyệt được ngay. Dấu × trên tab là Gỡ Tài liệu.
- Hồ sơ lưu trong app (SQLite trong thư mục dữ liệu): bản sao PDF, kết quả OCR, trạng thái Duyệt. Tự lưu mỗi thay đổi, không hỏi khi đóng; không mã hoá; không lưu lịch sử Hoàn tác. Mỗi Tài liệu hiện Chưa xuất / Đã xuất / Đã sửa sau lần xuất.

## Xử lý ảnh & OCR
- Dựng trang bằng pdfium-render. Không dùng MuPDF hay bất kỳ phụ thuộc AGPL/GPL nào (ADR-0002).
- OCR: Tesseract `vie` (best) mặc định, đóng gói sẵn; Apple Vision là tuỳ chọn trên macOS. Engine OCR thay được qua một interface. Đã so hai engine trên `pdfs/` (`docs/research/so-sanh-tesseract-va-apple-vision.md`): giữ Tesseract mặc định.

## Nhận diện Thực thể
- Nhãn che (xem `GLOSSARY.md`), theo thứ tự: `Tên người` (Tên nhãn `Người #1`), `Địa chỉ`, `Số văn bản`, `Giấy tờ` (CCCD/CMND/hộ chiếu/số giam, tài khoản, biển số, điện thoại, email, số khung, số máy, IMEI), `Khu vực`, `Tổ chức`, `Con dấu, chữ ký` (Vùng che vẽ tay hoặc Đề xuất con dấu, ticket 23), `Khác` (Nhãn che tự đặt). Ngày sinh mặc định không che (ticket 21).
- Không che: số bản án/thụ lý/quyết định, ngày xét xử, giới tính, dân tộc, quốc tịch, nghề nghiệp, trình độ văn hoá.
- Địa chỉ: che **toàn bộ cụm** kể cả tỉnh/thành.
- **Mặc định che mọi Thực thể**, kể cả người tiến hành tố tụng; người dùng bật Giữ lại khi Duyệt.
- MVP: (1) luật/mẫu câu theo cấu trúc bản án, cáo trạng ("sinh năm", "Nơi cư trú:", "Bố đẻ:", "Số giam:", "CCCD số", "Thẩm phán…: Ông …"…); (2) Che đồng loạt: tìm mọi Lần nhắc khác của Thực thể đã biết, so khớp mờ chịu lỗi OCR. Giai đoạn 2: NER (PhoBERT-base MIT hoặc XLM-R, ONNX).

## Gom Thực thể
- Họ tên đầy đủ giống nhau sau chuẩn hoá (khớp mờ) → cùng Thực thể.
- Tên gọi ngắn ("bị cáo T"): xét Người có họ tên trong cùng Tài liệu, không có ai thì xét cả Hồ sơ; đúng **một** người mang tên gọi đó thì gán, nhiều người → Chưa chắc.
- Duyệt cho phép gộp/tách Thực thể.

## Tên nhãn
- Dạng `<Nhãn che> #<n>`, duy nhất trong Hồ sơ, đánh số theo thứ tự xuất hiện đầu tiên (theo thứ tự Tài liệu thêm vào Hồ sơ, rồi vị trí trong Tài liệu).
- Thực thể Giữ lại không chiếm số.
- Kiểu nhãn NQ 03/2017 ("Nguyễn Văn A", NLQ1) để sau, nhưng thiết kế để thay được.

## Duyệt (bắt buộc trước khi xuất)
- Nút chia ba cấp, mỗi cấp một chỗ: việc của cả app (mở, xuất tất cả, Cài đặt) trên thanh tab; việc của Tài liệu đang xem trên thanh công cụ (Hoàn tác/Làm lại, công cụ Bôi chữ/Vẽ Vùng che, Đề xuất che; lật trang, zoom; menu ⋯ cho Dữ liệu chuẩn; nút chính Xuất Bản đã che); việc trên thứ đang chọn (gắn Vùng che vẽ tay vào Thực thể, xoá nó, bỏ một Lần nhắc) trong thẻ "Đang chọn" ở đầu cột phải.
- Giữa: trang đang xem (mặc định vừa bề ngang khung), Vùng che bán trong suốt kèm Tên nhãn, vẽ/sửa/xoá Vùng che bằng tay. Phải: hai thẻ Thực thể (theo Nhãn che, chỗ Chưa chắc có thanh báo riêng; Giữ lại, sửa, xoá hiện khi rê chuột; số Lần nhắc; gộp/tách) và Tìm để che.
- Bấm vào một Thực thể thì tô sáng mọi Lần nhắc của nó.
- Thêm Tài liệu chỉ OCR rồi Che đồng loạt các Thực thể đã có của Hồ sơ, không tự Đề xuất. Nút Đề xuất che (cho Tài liệu đang xem, bấm được khi OCR đã xong) mở popup chọn Nhãn che rồi mới nhận diện; OCR thất bại thì chỉ chọn được Con dấu, chữ ký (ticket 24).
- Thực thể mới luôn được Che đồng loạt trên mọi Tài liệu của Hồ sơ, trừ khi đang ở chế độ Đánh dấu Dữ liệu chuẩn (menu ⋯ Dữ liệu chuẩn, chỉ dùng được trong Hồ sơ một Tài liệu): khi đó không Đề xuất, không Che đồng loạt.
- Tìm để che hàng loạt: mặc định khớp chính xác, không phân biệt hoa/thường; tuỳ chọn "bỏ qua dấu" và "chịu lỗi OCR"; người dùng chọn từng kết quả rồi gắn vào một Thực thể có sẵn hoặc mới.
- Undo/Redo. Giao diện tiếng Việt.

## Bản đã che (ADR-0001)
- Dựng mỗi trang thành **một ảnh**, tô đặc pixel tại Vùng che, ghi vào PDF **mới**; không sao chép object hay metadata nào từ file gốc.
- Ô đen, chữ Tên nhãn màu trắng; ô quá ngắn thì nới rộng theo chiều ngang cho vừa Tên nhãn.
- Lớp chữ ẩn từ OCR, thông tin bị che đã thay bằng Tên nhãn.
- Ảnh trang ghi theo Mẫu xuất chọn trong Cài đặt: mặc định Giữ nguyên (màu JPEG, độ phân giải gốc); có Cân bằng (xám, 200dpi), Nhẹ nhất (đen trắng 1-bit, 300dpi) và Tuỳ chỉnh (kiểu màu, độ phân giải, chất lượng JPEG). Không bao giờ nét hơn bản scan.
- Mỗi Tài liệu xuất `<tên gốc>_da-che.pdf` vào thư mục người dùng chọn; xuất được cả mọi Tài liệu của Hồ sơ một lần. Bảng đối chiếu xuất cho cả Hồ sơ.

## Kiến trúc
- Cargo workspace: `engine` (Rust thuần, không phụ thuộc Tauri), `cli` (chạy bộ đo, test), `app` (Tauri + **React**, chỉ gọi vào `engine`).
- Đóng gói: macOS `.dmg` (Apple Silicon, macOS 15 trở lên; không làm bản Intel), Windows `setup.exe` (x64, NSIS; MSI không lưu được tên app tiếng Việt). Không làm Linux. Không tự cập nhật. MVP chưa ký số; kèm hướng dẫn mở app lần đầu.

## Tiêu chí hoàn thành
- Có dữ liệu chuẩn (đánh dấu tay, người dùng duyệt) cho 6 file trong `pdfs/`.
- Độ phủ đề xuất tự động ≥ 95% với Người và Địa chỉ trên bản scan 300dpi, đo theo từng Nhãn che qua `cli`.
- Chạy OCR lại trên Bản đã che không tìm thấy chữ gốc nào của Thực thể bị che.
- Dưới 5 giây/trang trên laptop bình thường; tài liệu ~200 trang vẫn chạy được.
