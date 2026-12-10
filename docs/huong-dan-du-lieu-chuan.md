# Đánh dấu dữ liệu chuẩn

Dữ liệu chuẩn là danh sách **mọi** Thực thể cần che trong một Tài liệu, cùng **mọi** Lần nhắc của chúng. Đây là thước đo cho nhận diện tự động (`hoso eval`), nên cần đầy đủ và chính xác hơn mức một lần Duyệt bình thường. File nằm cạnh Tài liệu (`pdfs/<tên>.truth.json`) và không bao giờ được commit.

## Đánh dấu những gì

Đánh dấu mọi thứ phần mềm **nên che theo mặc định**, theo đúng Nhãn che trong `GLOSSARY.md`:

- **Tên người**: kể cả người tiến hành tố tụng (thẩm phán, hội thẩm, thư ký, kiểm sát viên…), vì mặc định là che hết rồi bỏ che khi Duyệt.
- **Địa chỉ**: cả cụm, kể cả tỉnh/thành.
- **Số văn bản**: số bản án, thụ lý, quyết định, cáo trạng, biên bản, kết luận giám định. Không đánh dấu số của văn bản pháp luật công khai (Nghị quyết, Nghị định, Thông tư, Luật).
- **Giấy tờ**: mọi số, mã định danh: CCCD/CMND/hộ chiếu, số giam, số tài khoản, biển số, số điện thoại, email, số khung, số máy, IMEI. Chỉ đánh dấu phần số, không gồm chữ dẫn như "số khung:".
- **Khu vực**: chỉ phần địa danh có từ chỉ cấp (xã, phường, thị trấn, huyện, quận, thị xã, thành phố, khu vực…) đứng ngay sau tên một cơ quan nhà nước, không gồm tên cơ quan. Ví dụ "khu vực 10 - Hà Nội" sau "Tòa án nhân dân", "xã Phú Minh" sau "Công an", "huyện Gia Lâm" sau "Ủy ban nhân dân". Cùng một nơi đứng sau mọi cơ quan, mọi cách viết, gắn vào cùng một Thực thể. Không đánh dấu: địa danh đứng riêng trong thân bài ("ở thị xã Sơn Tây"), địa danh không có từ chỉ cấp ("Trường THCS Phú Minh"), cấp tỉnh hay thành phố trực thuộc trung ương đứng riêng ("Tòa án nhân dân thành phố Hà Nội"). Tên tỉnh đi kèm cấp dưới ("xã X, tỉnh Y") thì gộp vào Lần nhắc đó.
- **Tổ chức**: doanh nghiệp, hợp tác xã, ngân hàng, tổ chức khác không phải cơ quan nhà nước. Cả cụm tên, kể cả loại hình ("Công ty TNHH") và chi nhánh.
- **Khác**, có Nhãn che tự đặt: chỗ không thuộc Nhãn che nào (ví dụ "Trường học").

Không đánh dấu: ngày sinh, năm sinh (mặc định không che; muốn che thì đánh dấu tay vào Khác khi Duyệt), ngày xét xử, giới tính, dân tộc, quốc tịch, nghề nghiệp, trình độ văn hoá. Con dấu, chữ ký là hình, không phải Thực thể nên không có trong Dữ liệu chuẩn.

Dữ liệu chuẩn làm theo Nhãn che cũ (Ngày sinh, Liên lạc, Biển số, Tài khoản) không mở được nữa: app báo lỗi, cần làm lại.

Mỗi Thực thể chỉ đánh dấu một lần, với mọi Lần nhắc gắn vào cùng một Thực thể. Ví dụ "Khuất Văn T", "bị cáo T" và tên bị OCR đọc sai đều thuộc cùng một Người. Như vậy bộ đo kiểm tra được cả việc gom Thực thể (ticket 05).

## Cách làm trong app

1. Mở Tài liệu và chờ OCR xong, rồi bấm nút **⋯** trên thanh công cụ → **Đánh dấu Dữ liệu chuẩn**, **trước khi tạo Thực thể nào**. Thanh công cụ hiện nhãn "Dữ liệu chuẩn". Ở chế độ này app không Đề xuất (nút **Đề xuất che** bị mờ) và không Che đồng loạt: tạo Thực thể mới thì chỉ những chỗ anh/chị chọn được gắn vào. Dữ liệu chuẩn là thước đo cho nhận diện tự động, nên không được bắt đầu từ chính kết quả của nó. Hồ sơ đã có Thực thể thì không bật được nữa: Hoàn tác hoặc xoá hết Thực thể trước.
2. **Bôi đen chữ** trên trang (công cụ "Bôi chữ") rồi chọn trong menu hiện ra: "Thêm vào" Thực thể có sẵn, "Thực thể mới" theo Nhãn che, hoặc "Tìm mọi chỗ giống thế này".
3. **Tìm để che** (thẻ thứ hai ở cột phải): gõ tên hoặc địa chỉ, bật "Chịu lỗi OCR" và "Bỏ qua dấu" để bắt cả chỗ OCR đọc sai. Bỏ chọn kết quả không đúng, rồi gắn vào Thực thể mới (chọn Nhãn che) hoặc Thực thể có sẵn. Với Người, tìm cả Tên gọi ("Thanh" trong "bị cáo Thanh") rồi "Thêm vào" đúng người.
4. **Chỗ OCR đọc sai quá xa** (không bôi đen hay tìm được): chọn công cụ **Vẽ Vùng che** (hoặc giữ Shift) và kéo chuột vẽ, rồi ở thẻ "Đang chọn" đầu cột phải bấm "Gắn vào Thực thể".
5. **Soát**: bấm một Thực thể ở thẻ Thực thể (cột phải) để xem danh sách Lần nhắc (được tô sáng trên trang). Gắn nhầm người: chọn Lần nhắc rồi "Tách", và "Gộp vào…" người đúng.
6. **Gắn nhầm**: bấm vào Vùng che của Thực thể trên trang, rồi ở thẻ "Đang chọn" bấm "Bỏ Lần nhắc này". Sai Nhãn che: rê chuột vào dòng Thực thể, bấm nút bút chì, chọn Nhãn che đúng rồi Lưu. Làm nhầm thì ⌘Z (Hoàn tác).
7. Xem lại từng trang, rồi bấm **⋯ → Lưu Dữ liệu chuẩn…** (mặc định `<tên>.truth.json` cạnh Tài liệu). Chưa bật Đánh dấu Dữ liệu chuẩn thì app hỏi lại trước khi lưu.
8. Muốn sửa tiếp: mở Tài liệu, chờ OCR xong, bấm **⋯ → Mở Dữ liệu chuẩn để sửa…**. App tự bật Đánh dấu Dữ liệu chuẩn cho Tài liệu đó.

## Đo

```sh
PDFIUM_LIB_DIR=vendor/pdfium/lib TESSDATA_DIR=vendor/tessdata cargo run -q -p hoso -- eval pdfs
```

Kiểm tra rò rỉ một Bản đã che:

```sh
PDFIUM_LIB_DIR=vendor/pdfium/lib TESSDATA_DIR=vendor/tessdata \
  cargo run -q -p hoso -- verify pdfs/<tên>_da-che.pdf --values pdfs/<tên>.truth.json
```
