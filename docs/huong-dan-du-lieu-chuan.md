# Đánh dấu dữ liệu chuẩn

Dữ liệu chuẩn là danh sách **mọi** Thực thể cần che trong một Tài liệu, cùng **mọi** Lần nhắc của chúng. Đây là thước đo cho nhận diện tự động (`hoso eval`), nên cần đầy đủ và chính xác hơn mức một lần Duyệt bình thường. File nằm cạnh Tài liệu (`pdfs/<tên>.truth.json`) và không bao giờ được commit.

## Đánh dấu những gì

Đánh dấu mọi thứ phần mềm **nên che theo mặc định**:

- **Người**: kể cả người tiến hành tố tụng (thẩm phán, hội thẩm, thư ký, kiểm sát viên…), vì mặc định là che hết rồi bỏ che khi Duyệt.
- **Địa chỉ**: cả cụm, kể cả tỉnh/thành.
- **Giấy tờ**: CCCD/CMND/hộ chiếu, số giam.
- **Số văn bản**: số bản án, thụ lý, quyết định, cáo trạng, biên bản, kết luận giám định. Không đánh dấu số của văn bản pháp luật công khai (Nghị quyết, Nghị định, Thông tư, Luật).
- **Liên lạc, Biển số, Tài khoản, Tổ chức** (tổ chức của đương sự).
- **Khu vực**: địa danh hành chính đứng riêng, chỉ phần địa danh, không gồm tên cơ quan. Ví dụ "khu vực 10 - Hà Nội" sau "Tòa án nhân dân", "xã Phú Minh" sau "Công an", "thị xã Sơn Tây" trong thân bài. Các cơ quan cùng khu vực, mọi cách viết, gắn vào cùng một Thực thể. Không đánh dấu cấp tỉnh hay thành phố trực thuộc trung ương đứng riêng ("Tòa án nhân dân thành phố Hà Nội"); tên tỉnh đi kèm cấp dưới ("xã X, tỉnh Y") thì gộp vào Lần nhắc đó.
- **Khác**, có đặt tên loại: số khung, số máy ("Số khung", "Số máy"), IMEI; chỗ không thuộc Loại nào (ví dụ "Trường học"). Chỉ đánh dấu phần số, không gồm chữ "số khung:".

Không đánh dấu: ngày sinh, năm sinh (phần mềm không tự đề xuất; muốn che thì đánh dấu tay khi Duyệt), ngày xét xử, giới tính, dân tộc, quốc tịch, nghề nghiệp, trình độ văn hoá.

Mỗi Thực thể chỉ đánh dấu một lần, với mọi Lần nhắc gắn vào cùng một Thực thể. Ví dụ "Khuất Văn T", "bị cáo T" và tên bị OCR đọc sai đều thuộc cùng một Người. Như vậy bộ đo kiểm tra được cả việc gom Thực thể (ticket 05).

## Cách làm trong app

1. **Tắt "Tự đề xuất khi mở"** trong ⚙ Cài đặt (hoặc ở màn hình chào khi chưa mở Tài liệu nào), rồi mở Tài liệu và chờ OCR xong. Dữ liệu chuẩn là thước đo cho nhận diện tự động, nên không được bắt đầu từ chính các Đề xuất của nó. Vì vậy cũng đừng bấm nút **Đề xuất** trên thanh công cụ. Khi chưa có Đề xuất, app cũng không Lan truyền: tạo Thực thể mới thì chỉ những chỗ anh/chị chọn được gắn vào.
2. **Bôi đen chữ** trên trang (công cụ "Bôi chữ") rồi chọn trong menu hiện ra: "Thêm vào" Thực thể có sẵn, "Thực thể mới" theo Loại, hoặc "Tìm mọi chỗ giống thế này".
3. **Tìm để che** (thẻ thứ hai ở cột phải): gõ tên hoặc địa chỉ, bật "Chịu lỗi OCR" và "Bỏ qua dấu" để bắt cả chỗ OCR đọc sai. Bỏ chọn kết quả không đúng, rồi gắn vào Thực thể mới (chọn Loại) hoặc Thực thể có sẵn. Với Người, tìm cả Tên gọi ("Thanh" trong "bị cáo Thanh") rồi "Thêm vào" đúng người.
4. **Chỗ OCR đọc sai quá xa** (không bôi đen hay tìm được): chọn công cụ **Vẽ Vùng che** (hoặc giữ Shift) và kéo chuột vẽ, rồi ở thẻ "Đang chọn" đầu cột phải bấm "Gắn vào Thực thể".
5. **Soát**: bấm một Thực thể ở thẻ Thực thể (cột phải) để xem danh sách Lần nhắc (được tô sáng trên trang). Gắn nhầm người: chọn Lần nhắc rồi "Tách", và "Gộp vào…" người đúng.
6. **Gắn nhầm**: bấm vào Vùng che của Thực thể trên trang, rồi ở thẻ "Đang chọn" bấm "Bỏ Lần nhắc này". Sai Loại: rê chuột vào dòng Thực thể, bấm nút bút chì, chọn Loại đúng rồi Lưu. Làm nhầm thì ⌘Z (Hoàn tác).
7. Xem lại từng trang, rồi bấm nút **⋯** trên thanh công cụ → **Lưu dữ liệu chuẩn…** (mặc định `<tên>.truth.json` cạnh Tài liệu).
8. Muốn sửa tiếp: mở Tài liệu, chờ OCR xong, bấm **⋯ → Mở dữ liệu chuẩn để sửa…**.

## Đo

```sh
PDFIUM_LIB_DIR=vendor/pdfium/lib TESSDATA_DIR=vendor/tessdata cargo run -q -p hoso -- eval pdfs
```

Kiểm tra rò rỉ một Bản đã che:

```sh
PDFIUM_LIB_DIR=vendor/pdfium/lib TESSDATA_DIR=vendor/tessdata \
  cargo run -q -p hoso -- verify pdfs/<tên>_da-che.pdf --values pdfs/<tên>.truth.json
```
