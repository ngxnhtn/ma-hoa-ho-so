# Spec: Redaction MVP

Phần mềm desktop **hoàn toàn offline** (macOS + Windows) che thông tin cá nhân trên bản án, cáo trạng tiếng Việt dạng PDF scan, thay bằng Nhãn nhất quán. Thuật ngữ theo `GLOSSARY.md`. Quyết định kiến trúc: `docs/adr/`. Tra cứu công nghệ: `docs/research/offline-vietnamese-ocr-ner.md`.

## Đầu vào
- PDF scan, chất lượng đa dạng; đa số 300dpi từ máy Canon iR-ADV (PDF dạng MRC: nền JPEG + nhiều mask CCITT), có trường hợp chụp điện thoại.
- Bộ mẫu thật ở `pdfs/` (6 file, 6–8 trang). **Không commit** (`.gitignore`), snapshot test cũng chỉ lưu cục bộ.
- Phải chịu được tài liệu tới ~200 trang.

## Tài liệu và tab
- Mỗi Tài liệu độc lập: Thực thể, Nhãn, Vùng che và trạng thái Duyệt riêng (mỗi Tài liệu một Hồ sơ). Hai Tài liệu không dùng chung Nhãn.
- Mở nhiều Tài liệu cùng lúc (chọn nhiều file, kéo thả vào cửa sổ), mỗi Tài liệu một tab. OCR lần lượt theo hàng đợi; tab nào xong thì Duyệt được ngay.
- Không lưu file công việc: đóng tab hoặc đóng app khi còn thay đổi chưa xuất thì hỏi lại.

## Xử lý ảnh & OCR
- Dựng trang bằng pdfium-render. Không dùng MuPDF hay bất kỳ phụ thuộc AGPL/GPL nào (ADR-0002).
- Tiền xử lý: chỉnh nghiêng, khử nhiễu, nhị phân hoá, nâng độ phân giải nếu < 300dpi.
- OCR: Tesseract `vie` (best) mặc định, đóng gói sẵn; Apple Vision là tuỳ chọn trên macOS. Engine OCR thay được qua một interface; so sánh hai engine trên `pdfs/` trước khi chốt mặc định.
- Tính độ tin cậy OCR theo trang; trang thấp → Cần duyệt; trang gần như không đọc được → "cần che tay".
- Bỏ qua dấu mộc, chữ viết tay, chữ ký trong nhận diện tự động (che tay nếu cần).

## Nhận diện Thực thể
- Loại thực thể và Nhãn: `Người`, `Địa chỉ`, `Giấy tờ` (CCCD/CMND/hộ chiếu/số giam), `Ngày sinh` (cả năm sinh), `Liên lạc`, `Biển số`, `Tài khoản`, `Tổ chức`.
- Không che: số bản án/thụ lý/quyết định, ngày xét xử, giới tính, dân tộc, quốc tịch, nghề nghiệp, trình độ văn hoá.
- Địa chỉ: che **toàn bộ cụm** kể cả tỉnh/thành.
- **Mặc định che mọi Thực thể**, kể cả người tiến hành tố tụng; người dùng bật Giữ lại khi Duyệt.
- MVP: (1) luật/mẫu câu theo cấu trúc bản án, cáo trạng ("sinh năm", "Nơi cư trú:", "Bố đẻ:", "Số giam:", "CCCD số", "Thẩm phán…: Ông …"…); (2) lan truyền: tìm mọi Lần nhắc khác của Thực thể đã biết, so khớp mờ chịu lỗi OCR. Giai đoạn 2: NER (PhoBERT-base MIT hoặc XLM-R, ONNX).

## Gom Thực thể
- Họ tên đầy đủ giống nhau sau chuẩn hoá (khớp mờ) → cùng Thực thể.
- Tên gọi ngắn ("bị cáo T") chỉ gán khi Hồ sơ có đúng **một** người mang tên gọi đó; mơ hồ → Cần duyệt.
- Duyệt cho phép gộp/tách Thực thể.

## Nhãn
- Dạng `<Loại> #<n>`, duy nhất trong Hồ sơ, đánh số theo thứ tự xuất hiện đầu tiên.
- Thực thể Giữ lại không chiếm số.
- Kiểu nhãn NQ 03/2017 ("Nguyễn Văn A", NLQ1) để sau, nhưng thiết kế để thay được.

## Duyệt (bắt buộc trước khi xuất)
- Trái: ảnh thu nhỏ các trang, có cờ Cần duyệt. Giữa: trang đang xem, Vùng che bán trong suốt kèm Nhãn, vẽ/sửa/xoá Vùng che bằng tay. Phải: danh sách Thực thể theo Loại, có công tắc Giữ lại, sửa Nhãn, số Lần nhắc, gộp/tách.
- Bấm vào một Thực thể thì tô sáng mọi Lần nhắc của nó.
- Tìm để che hàng loạt: mặc định khớp chính xác, không phân biệt hoa/thường; tuỳ chọn "bỏ qua dấu" và "chịu lỗi OCR"; người dùng chọn từng kết quả rồi gắn vào một Thực thể có sẵn hoặc mới.
- Undo/Redo. Giao diện tiếng Việt. Trang nào xử lý xong thì duyệt được ngay.

## Bản đã che (ADR-0001)
- Dựng mỗi trang thành **một ảnh**, tô đặc pixel tại Vùng che, ghi vào PDF **mới**; không sao chép object hay metadata nào từ file gốc.
- Ô đen, chữ Nhãn màu trắng; ô quá ngắn thì nới rộng theo chiều ngang cho vừa Nhãn.
- Lớp chữ ẩn từ OCR, thông tin bị che đã thay bằng Nhãn.
- Giữ độ phân giải gốc, giữ màu (JPEG); tuỳ chọn "nén mạnh" chuyển sang ảnh xám.
- Mỗi Tài liệu xuất `<tên gốc>_da-che.pdf` vào thư mục người dùng chọn; xuất được cả mọi tab một lần.
- Bảng đối chiếu: một file cho mỗi Tài liệu, xuất CSV/XLSX khi người dùng bấm nút; không bao giờ nhúng vào Bản đã che.

## Kiến trúc
- Cargo workspace: `engine` (Rust thuần, không phụ thuộc Tauri), `cli` (chạy bộ đo, test), `app` (Tauri + **React**, chỉ gọi vào `engine`).
- Đóng gói: macOS `.dmg` (Apple Silicon và Intel), Windows `.msi` (x64). Không làm Linux. Không tự cập nhật. MVP chưa ký số; kèm hướng dẫn mở app lần đầu.

## Tiêu chí hoàn thành
- Có dữ liệu chuẩn (đánh dấu tay, người dùng duyệt) cho 6 file trong `pdfs/`.
- Độ phủ đề xuất tự động ≥ 95% với Người và Địa chỉ trên bản scan 300dpi, đo theo từng Loại qua `cli`.
- Chạy OCR lại trên Bản đã che không tìm thấy chữ gốc nào của Thực thể bị che.
- Dưới 5 giây/trang trên laptop bình thường; tài liệu ~200 trang vẫn chạy được.
