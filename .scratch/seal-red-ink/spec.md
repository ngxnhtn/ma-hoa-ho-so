# Spec: Tẩy mực đỏ trong Vùng che Con dấu, chữ ký

Thay cách xử lý **Vùng che** mang **Nhãn che Con dấu, chữ ký**: thay vì tô đặc hình chữ nhật kèm chữ `Con dấu, chữ ký` (che mất chữ văn bản khi dấu giáp lai, dấu bút lục đóng đè lên), tẩy phần mực đỏ trong vùng thành màu giấy để ẩn dấu mà không lem vào chữ. Đã chốt với người dùng qua grill 8 câu, ngày 2026-12-23. Thuật ngữ theo `GLOSSARY.md`.

## Không làm
- **Không đổi thuật toán nhận diện dấu** (`find_seals`, Đề xuất con dấu): dấu bút lục và dấu giáp lai vẫn là các dấu đỏ hiện đã được Đề xuất bắt; thay đổi này chỉ đổi cách xoá. Loại dấu chưa được nhận ra thì làm việc khác.
- **Không áp dụng cho Vùng che của Thực thể hay Vùng che vẽ tay không mang nhãn Con dấu, chữ ký**: các Vùng này vẫn tô đặc kèm Tên nhãn như cũ.
- **Không cố phục hồi nét chữ đen dưới chỗ mực đỏ phủ trực tiếp**: chỉ đổi pixel mực đỏ sang màu giấy; nét chữ đen có thể khuyết nhẹ vài điểm ảnh ở chỗ bị phủ nhưng không lem, vẫn đọc được.
- **Không đặt tên mới**: vẫn gọi khái niệm là **Vùng che Con dấu, chữ ký**, giữ `seal` và `SEAL_LABEL`; chỉ sửa định nghĩa trong `GLOSSARY.md`.
- **Không lọc từ OCR theo màu ngoài Vùng che Con dấu, chữ ký**.

## Phạm vi và cách tẩy
- Mọi Vùng che mang Nhãn che Con dấu, chữ ký — cả do Đề xuất con dấu đặt lẫn vùng người dùng vẽ tay rồi gắn nhãn này — đều tẩy mực đỏ thay vì tô đặc.
- Chỉ xét pixel nằm trong hình chữ nhật của Vùng che; muốn tẩy rộng hơn thì người dùng kéo rộng Vùng che. Không tự nới theo vệt đỏ liền kề.
- Pixel được nhận là mực đỏ khi kênh đỏ trội và sắc gần đỏ/hồng, gồm cả viền chuyển sắc đỏ hồng nhạt giữa mực đỏ và giấy; giấy ngà, mực đen, xanh, xám thì không.
- Pixel mực đỏ được đổi thành **màu giấy ước lượng tại chỗ** (trung vị các pixel sáng không đỏ trong/quanh vùng), lùi về trắng nếu không có mẫu, để không lộ mảng trắng trên giấy ngà hoặc giấy xám.
- Việc tẩy làm trên ảnh màu trước khi ghi ảnh xuất, nên đúng ở cả ba Mẫu xuất: Màu, Xám và Đen trắng 1-bit.
- Chữ đen bên dưới Vùng con dấu còn nguyên trên ảnh; mực đỏ khác ngoài Vùng che không bị đụng tới.

## Chữ nhãn và lớp chữ ẩn
- Bản đã che **không in chữ `Con dấu, chữ ký`** và không kẻ ô cho Vùng che Con dấu, chữ ký; vùng cũng không bị nới cho vừa chữ nhãn.
- Lớp chữ ẩn **giữ các từ OCR của chữ đen bên dưới** Vùng con dấu (tìm kiếm, copy được như chữ còn nhìn thấy).
- Từ OCR nằm chủ yếu trên mực đỏ của chính con dấu bị **lọc bỏ khỏi lớp chữ ẩn** khi xuất, để chữ đã tẩy trên ảnh không còn tìm/copy được; từ của chữ đen bên dưới vẫn còn.
- Con dấu không phải Thực thể nên chữ của dấu không tính là Rò rỉ theo glossary; việc lọc chỉ để lớp chữ khớp với ảnh.

## Màn hình Duyệt
- Vùng che Con dấu, chữ ký trên trang Duyệt chỉ hiện **viền màu hồng** (`--t-seal`), không tô mờ, không chữ `Con dấu, chữ ký`, để thấy chữ bên dưới; khi đang chọn thì viền đậm hơn.
- Vùng che thường (vẽ tay không nhãn, Thực thể) giữ nguyên cách hiển thị cũ.
- Lời giải thích ở thẻ "Đang chọn", Cài đặt → Bản đã che cập nhật theo cách tẩy mực đỏ.

## Câu hỏi đã chốt (2026-12-23, người dùng chọn theo đề xuất)
- **Q1 — Phạm vi:** mọi Vùng che mang nhãn Con dấu, chữ ký dùng cơ chế tẩy mực đỏ; các Vùng khác không đổi; tẩy chỉ trong hình chữ nhật của Vùng.
- **Q2 — "Dấu bút lục":** là dấu đỏ hiện đã được Đề xuất con dấu nhận ra; giữ nguyên `find_seals`, chỉ đổi khâu xoá.
- **Q3 — Màu thay thế:** màu giấy ước lượng tại chỗ (trung vị pixel sáng không đỏ trong/quanh vùng, lùi về trắng).
- **Q4 — Đỏ đè lên nét chữ đen:** chỉ đổi pixel đỏ (kể cả viền hồng chuyển sắc) sang màu giấy; chấp nhận nét chữ đen bị phủ có thể khuyết nhẹ vài điểm ảnh, không cố phục hồi.
- **Q5 — Chữ nhãn và lớp chữ ẩn:** bỏ chữ `Con dấu, chữ ký` trên ảnh; lớp chữ ẩn giữ từ OCR dưới Vùng dấu; glossary bỏ câu "Vùng che in chữ Con dấu, chữ ký".
- **Q6 — Màn hình Duyệt:** chỉ viền hồng, không tô mờ, không chữ; đang chọn thì viền đậm.
- **Q7 — Tên gọi:** giữ tên "Vùng che Con dấu, chữ ký", sửa định nghĩa trong `GLOSSARY.md`.
- **Q8 — Chữ OCR của chính con dấu:** lọc bỏ từ nằm chủ yếu trên mực đỏ, chỉ giữ từ của chữ đen bên dưới.

## Kiểm tra khi xong
- Vùng che Con dấu, chữ ký trên ảnh scan giấy ngà: mực đỏ (kể cả viền hồng nhạt) biến thành màu giấy, không phải trắng thuần; chữ đen bên dưới còn đen, đọc được; mực đỏ ngoài Vùng che còn nguyên.
- Vùng con dấu trên vùng giấy trống: không có ô đen hay chữ `Con dấu, chữ ký` trên Bản đã che; vùng không bị nới.
- Xuất Màu, Xám, Đen trắng đều tẩy sạch mực đỏ (trước đây Xám/Đen trắng biến mực đỏ thành xám đậm/đen).
- Lớp chữ ẩn: từ OCR của chính chữ đỏ trong dấu không còn trong PDF xuất ra; từ của chữ đen bên dưới dấu và chữ đỏ ngoài Vùng che vẫn còn.
- Vùng che thường của Thực thể, vẽ tay không nhãn vẫn tô đặc kèm nhãn ở mọi chế độ xuất như cũ; Hoàn tác/Làm lại, lưu mở Hồ sơ cũ vẫn nguyên.
- Màn hình Duyệt: Vùng con dấu chỉ viền hồng, không tô mờ, không chữ; vùng thường không đổi.
