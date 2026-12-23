# 01: Tẩy mực đỏ trong Vùng che Con dấu, chữ ký

**What to build:** Vùng che mang Nhãn che Con dấu, chữ ký (do Đề xuất con dấu đặt hay người dùng vẽ tay rồi gắn nhãn) không tô đặc kèm chữ `Con dấu, chữ ký` nữa; trong Bản đã che, mực đỏ trong vùng được đổi thành màu giấy ước lượng tại chỗ để ẩn con dấu mà chữ đen văn bản bên dưới vẫn đọc được. Bỏ chữ OCR của chính con dấu khỏi lớp chữ ẩn, giữ chữ đen dưới dấu; trên màn hình Duyệt chỉ hiện viền hồng, không tô mờ, không chữ. Vùng che Thực thể và vẽ tay thường giữ nguyên tô đặc; không đổi thuật toán nhận diện dấu.

**Blocked by:** None (can start immediately).

**Status:** done

- [x] Vùng che Con dấu, chữ ký tẩy pixel mực đỏ (kể cả viền chuyển sắc hồng) trong hình chữ nhật của nó thành màu giấy ước lượng tại chỗ (trung vị pixel sáng không đỏ trong/quanh vùng, lùi về trắng); chữ đen bên dưới còn nguyên; mực đỏ ngoài vùng không đổi
- [x] Việc tẩy đúng ở cả ba Mẫu xuất Màu, Xám, Đen trắng và mọi độ phân giải/chất lượng; Vùng che Thực thể và vẽ tay thường vẫn tô đặc kèm nhãn như cũ
- [x] Bản đã che không in chữ `Con dấu, chữ ký` cho Vùng con dấu và không nới Vùng cho vừa chữ nhãn
- [x] Lớp chữ ẩn giữ từ OCR của chữ đen dưới Vùng dấu, lọc bỏ từ nằm chủ yếu trên mực đỏ của chính con dấu khi xuất
- [x] Màn hình Duyệt: Vùng con dấu chỉ có viền màu hồng (`--t-seal`), không tô mờ, không chữ; đang chọn thì viền đậm; cập nhật lời giải thích ở thẻ "Đang chọn" và Cài đặt → Bản đã che
- [x] Test engine: màu giấy ước lượng khớp giấy ngà, chữ đen còn đọc được, không in nhãn/ô đen, đủ 3 chế độ xuất, lọc từ OCR đúng; test review cập nhật theo lớp chữ mới; `cargo test -p engine`, `tsc`/`vite build` xanh
- [x] `GLOSSARY.md` đã cập nhật `Vùng che`, `Bản đã che`, `Con dấu, chữ ký` theo hướng tẩy mực đỏ (đã làm lúc grill, giữ nguyên)

## Comments

- 2026-12-23, tạo ticket sau khi grill 8 câu (xem `../../seal-red-ink/spec.md`). Chưa thi công; chờ duyệt mới làm.
- 2026-12-23, xong ticket 01: engine thêm `red_ink` (nhận pixel mực đỏ kể cả viền hồng, ước lượng màu giấy tại chỗ bằng trung vị pixel sáng không đỏ trong/quanh vùng, lùi về trắng; tẩy mực đỏ trong Vùng che Con dấu, chữ ký; nhận từ OCR nằm chủ yếu trên mực đỏ); `LabeledRegion::is_seal`; xuất Bản đã che tẩy Vùng con dấu trước khi tô đặc Vùng khác, không in nhãn cho Vùng con dấu, lọc từ OCR trên mực đỏ khỏi lớp chữ ẩn; lớp chữ giữ từ OCR dưới Vùng con dấu; Vùng con dấu không bị nới cho vừa nhãn. Giao diện Duyệt: Vùng con dấu chỉ viền hồng `--t-seal`, không tô mờ, không chữ, đang chọn viền đậm; cập nhật lời giải thích ở `SelectionPanel`, `SettingsDialog`, chú thích `engine.ts`.
- Kiểm tra: thêm `engine/tests/seal_removal.rs` (5 test: màu giấy ước lượng + chữ đen còn + mực đỏ ngoài còn; không nhãn/ô đen; đủ 3 chế độ xuất; lọc từ OCR trên mực đỏ giữ chữ đen và chữ đỏ ngoài; mực đỏ ngoài Vùng che không làm từ chữ đen sát mép bị bỏ); cập nhật `engine/tests/review.rs` (lớp chữ không chèn nhãn, giữ từ dưới Vùng con dấu, không nới Vùng, nhận vân tay xuất cũ trước khi tẩy mực đỏ). `cargo test -p engine` xanh toàn bộ; `npm run build` (tsc + vite) và `cargo check -p hoso-app` đạt.
- Review 2 trục: Standards — sửa thuật ngữ "nhãn" thành "Tên nhãn", ghi ngoại lệ Vùng che Con dấu, chữ ký vào ADR-0001, gom giới hạn pixel vào `PxBounds`, đặt tên các ngưỡng màu, gom hex viền dấu về `SEAL_STROKE` cạnh `SEAL_COLOR`; Spec — lọc từ OCR chỉ xét mực đỏ trong Vùng che và chỉ bỏ từ khi mực đen không đáng kể so với mực đỏ (chữ đen thật bị dải đỏ đè vẫn giữ), Vùng con dấu trên màn Duyệt có `fill="transparent"` để vẫn bấm/kéo được và khi chọn vẫn viền hồng đậm, thêm `matches_export_for`/`matches_legacy_seal_export` nhận vân tay xuất cũ cho hồ sơ có Vùng con dấu và dùng ở trạng thái xuất + nâng vân tay khi mở hồ sơ, sửa dòng "Vùng che tô đặc ở mọi Mẫu xuất" trong glossary.
