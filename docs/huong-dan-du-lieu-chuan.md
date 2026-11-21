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

1. **Bỏ chọn "Tự đề xuất khi mở"** ở thanh trên cùng, rồi mở Tài liệu và chờ OCR xong. Dữ liệu chuẩn là thước đo cho nhận diện tự động, nên không được bắt đầu từ chính các Đề xuất của nó.
2. **Bôi đen chữ** trên trang rồi chọn trong menu hiện ra: "Thêm vào" Thực thể có sẵn, "Tạo mới" theo Loại, hoặc "Tìm mọi chỗ giống thế này".
3. **Tìm để che**: gõ tên hoặc địa chỉ, bật "Chịu lỗi OCR" và "Bỏ qua dấu" để bắt cả chỗ OCR đọc sai. Bỏ chọn kết quả không đúng, rồi gắn vào Thực thể mới (chọn Loại) hoặc Thực thể có sẵn.
4. **Chỗ OCR đọc sai quá xa** (không bôi đen hay tìm được): **giữ Shift** và kéo chuột vẽ Vùng che, rồi ở cột phải "Gắn Vùng che" vào Thực thể.
5. **Lan truyền**: khi tạo Thực thể mới, app tự gắn thêm mọi chỗ khác có cùng giá trị và, với Người, cả Tên gọi ("bị cáo Thanh"). Bấm Nhãn của Thực thể ở cột phải để xem danh sách Lần nhắc (được tô sáng trên trang) và **soát từng chỗ**: dữ liệu chuẩn phải là ý của người đánh dấu, không phải của phần mềm. Lần nhắc ⚠ Cần duyệt (hai người trùng Tên gọi) nằm đầu danh sách: bấm ✓ nếu đúng người, hoặc chọn rồi "Tách" và "Gộp vào…" người đúng.
6. **Gắn nhầm**: bấm vào Vùng che của Thực thể trên trang, chọn "Bỏ Lần nhắc này". Chỗ đã bỏ thì Lan truyền không gắn lại. Sai Loại: mở Thực thể, đổi Loại ở ô chọn cuối.
7. Xem lại từng trang, rồi bấm **Dữ liệu chuẩn → Lưu…** (mặc định `<tên>.truth.json` cạnh Tài liệu).
8. Muốn sửa tiếp: mở Tài liệu, chờ OCR xong, bấm **Dữ liệu chuẩn → Mở để sửa…**.

## Đo

```sh
PDFIUM_LIB_DIR=vendor/pdfium/lib TESSDATA_DIR=vendor/tessdata cargo run -q -p hoso -- eval pdfs
```

Kiểm tra rò rỉ một Bản đã che:

```sh
PDFIUM_LIB_DIR=vendor/pdfium/lib TESSDATA_DIR=vendor/tessdata \
  cargo run -q -p hoso -- verify pdfs/<tên>_da-che.pdf --values pdfs/<tên>.truth.json
```
