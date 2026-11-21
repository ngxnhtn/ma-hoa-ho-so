# 02: OCR và tìm để che hàng loạt có Nhãn

**What to build:** Khi mở Tài liệu, app chạy OCR bằng Tesseract `vie` (bản best), đặt sau một interface engine OCR thay được. Trong màn Duyệt, người dùng gõ một chuỗi để tìm. Mặc định tìm khớp chính xác, không phân biệt hoa/thường; có thêm tuỳ chọn "bỏ qua dấu" và "chịu lỗi OCR". Người dùng chọn hoặc bỏ từng kết quả rồi gắn vào một Thực thể có sẵn hoặc mới, kèm Loại thực thể. Mỗi kết quả được chọn trở thành một Lần nhắc có Vùng che. Thực thể được đánh Nhãn `<Loại> #<n>` theo thứ tự xuất hiện đầu tiên. Danh sách Thực thể ở cột phải, nhóm theo Loại. Bản đã che có ô đen với chữ Nhãn màu trắng (ô quá ngắn thì nới rộng theo chiều ngang cho vừa Nhãn) và có lớp chữ ẩn từ OCR, trong đó thông tin bị che đã thay bằng Nhãn.

**Blocked by:** 01

**Status:** done (chờ kiểm tra tay trên app)

- [ ] `cli ocr <pdf>` in ra từ, bounding box và độ tin cậy dạng JSON
- [ ] Tìm "Thanh" với "bỏ qua dấu" thì khớp cả "Thành"; "chịu lỗi OCR" thì khớp được các lỗi kiểu `I`↔`l`↔`1`
- [ ] Tên bị ngắt qua hai dòng vẫn là một Lần nhắc với nhiều Vùng che
- [ ] Nhãn hiển thị trên Vùng che trong màn Duyệt và trong Bản đã che
- [ ] Copy hoặc tìm kiếm chữ trong Bản đã che thấy Nhãn, không thấy giá trị gốc
