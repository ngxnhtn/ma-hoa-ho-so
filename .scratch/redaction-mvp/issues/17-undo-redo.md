# 17: Undo/Redo khi Duyệt

**What to build:** Trong mỗi tab, người dùng hoàn tác và làm lại mọi thao tác Duyệt: thêm, xoá Thực thể và Lần nhắc, gộp, tách, sửa (Loại, Tên loại, Nhãn tuỳ chỉnh), Giữ lại, xác nhận Lần nhắc Cần duyệt, Đề xuất, vẽ, sửa, xoá Vùng che. Phím tắt Cmd/Ctrl+Z và Shift+Cmd/Ctrl+Z, kèm nút trên thanh công cụ. Lịch sử riêng cho từng tab, chỉ giữ trong lúc mở app.

**Blocked by:** 06

**Status:** done (chờ kiểm tra tay)

- [x] Mỗi thao tác Duyệt kể trên Undo rồi Redo được, Nhãn và Vùng che trở lại đúng như trước
- [x] Thao tác mới sau Undo xoá phần Redo phía sau
- [x] Undo ở tab này không ảnh hưởng tab khác
- [x] Kéo, đổi cỡ một Vùng che là một bước Undo, không phải mỗi lần chuột di chuyển

## Comments

- 2026-11-22, quyết định trước khi làm:
  - Test ở một chỗ: lịch sử Duyệt trong engine (`Review`). Tách tab có sẵn theo cấu trúc (mỗi tab một lịch sử), không viết test riêng. Phím tắt và nút kiểm tra tay.
  - "Tự đề xuất khi mở" không phải một bước Hoàn tác; bấm nút Đề xuất thì là một bước.
  - "Mở dữ liệu chuẩn" Hoàn tác được.
- Cách làm: mỗi thao tác lưu nguyên trạng thái Duyệt trước đó (Hồ sơ dùng chung văn bản OCR nên bản sao rẻ), giữ 200 bước mỗi tab. Thao tác lỗi hay không đổi gì thì không thành bước. Vùng che vẽ tay chuyển từ giao diện vào backend để cùng một lịch sử; xuất lấy Vùng che từ backend.
- Sửa theo review:
  - Cmd/Ctrl+Z bị bỏ qua khi đang focus ô tick (Giữ lại) hay ô chọn (Gộp): giờ chỉ nhường cho ô gõ chữ.
  - Đề xuất giữ khoá Hồ sơ suốt lúc chạy, nên vẽ hay sửa Vùng che trong lúc đó làm đứng cửa sổ: giờ Đề xuất chạy trên bản sao; Hồ sơ bị sửa trong lúc đó thì báo bấm lại, không ghi đè.
  - Hoàn tác khi lịch sử trống vẫn đánh dấu tab có thay đổi.
  - Sau Hoàn tác, ô tick "tách" còn giữ chỉ số Lần nhắc cũ; Thực thể đang mở và danh sách "vừa dùng" có thể trỏ vào Thực thể đã mất.
  - Đổi tên `manual` thành `manual_regions`; test dùng số 200 thay vì hằng số của code.
- Cố ý giữ:
  - Menu Sửa của macOS vẫn là Hoàn tác/Làm lại của hệ thống: Cmd+Z vẫn Hoàn tác thao tác Duyệt (phím tắt được xử lý trước menu), nhưng bấm chuột vào mục menu chỉ Hoàn tác chữ trong ô gõ. Kiểm tra tay.
  - Kết quả Đề xuất về muộn hơn một thao tác vẽ ngay sau đó (khoảng vài mili giây) có thể hiện màn Duyệt cũ một lúc, tới thao tác kế tiếp.
  - `ManualRegion.id` vẫn là chuỗi do giao diện đặt.
