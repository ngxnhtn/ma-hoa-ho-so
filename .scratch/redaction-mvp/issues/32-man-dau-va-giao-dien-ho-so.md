# 32: Màn đầu và giao diện Hồ sơ

**What to build:** Khi engine đã có Hồ sơ nhiều Tài liệu (ticket 30) và app đã lưu được Hồ sơ (ticket 31), người dùng cần chỗ để tạo, chọn và mở lại Hồ sơ, và giao diện Duyệt cần cho thấy Thực thể dùng chung giữa các Tài liệu. Bật app lên là danh sách Hồ sơ; mở một Hồ sơ thì mỗi Tài liệu một tab; cột phải mặc định gọn theo Tài liệu đang xem nhưng xem được cả Hồ sơ; không còn lời hỏi khi đóng vì mọi thứ đã tự lưu.

**Blocked by:** 30, 31

**Status:** in-progress (pha A + B + C xong: còn người dùng kiểm tra tay trên app thật)

Màn đầu:
- [x] Bật app là danh sách Hồ sơ, mới sửa lên đầu: tên, số Tài liệu, ngày sửa gần nhất, số chỗ Chưa chắc còn lại, trạng thái xuất (`CaseList` + `list_cases` + `case_export_status`)
- [x] Tạo Hồ sơ mới, Đổi tên, Xoá (hỏi lại, nói rõ xoá sạch bản sao và công Duyệt; file PDF gốc trên máy không bị xoá)
- [x] Kéo thả PDF hoặc "Mở Tài liệu…" ở màn đầu tạo Hồ sơ mới, tên lấy theo file đầu tiên, sửa được (`open_documents`)

Trong một Hồ sơ:
- [x] Mỗi lúc mở một Hồ sơ; mỗi Tài liệu một tab theo thứ tự thêm vào. Tên Hồ sơ trên thanh tab, đổi tên được; nút "Hồ sơ" về màn đầu, không hỏi gì
- [x] "Thêm Tài liệu…" và kéo thả thêm PDF vào Hồ sơ đang mở; PDF đã có thì chuyển sang tab của nó (`add_case_documents`)
- [x] Dấu × trên tab là Gỡ khỏi Hồ sơ: hỏi lại, nói rõ không Hoàn tác được, Tên nhãn có thể đánh số lại, file gốc không bị xoá (`remove_case_document`)
- [x] Bỏ lời hỏi "còn thay đổi chưa xuất" khi đóng tab, đóng app, Cmd+Q (mọi thứ tự lưu vào kho)
- [x] Mỗi tab và mỗi dòng ở màn đầu hiện Chưa xuất / Đã xuất / Đã sửa sau lần xuất (`export_status`, `case_export_status`)

Cột phải:
- [x] Danh sách Thực thể mặc định chỉ hiện Thực thể có Lần nhắc ở Tài liệu đang xem; chip "Cả Hồ sơ" để xem hết. Số Lần nhắc ghi "3 ở đây · 9 cả Hồ sơ"
- [x] Màn chi tiết nhóm Lần nhắc theo Tài liệu; bấm một Lần nhắc ở Tài liệu khác thì chuyển sang tab đó, tới đúng trang
- [x] Thanh báo Chưa chắc và chế độ hỏi từng câu chỉ đếm Tài liệu đang xem; huy hiệu ⚠ trên từng tab (`tab_uncertain_counts`)

Thao tác trên cả Hồ sơ:
- [x] ⌘Z, ⌘⇧Z dùng lịch sử chung; Hoàn tác thay đổi ở Tài liệu khác thì chuyển sang tab đó (theo thứ tự Tài liệu)
- [x] Cách che Người chọn theo Hồ sơ; Cài đặt chỉ là mặc định cho Hồ sơ mới (tự có vì Hồ sơ dùng chung)
- [x] Xoá hết chỗ che: lời hỏi nói rõ áp cho cả Hồ sơ, N Tài liệu
- [x] Bảng đối chiếu xuất cho cả Hồ sơ (theo tên Hồ sơ trong kho; "Xuất tất cả" xuất một bảng duy nhất)
- [x] "Xuất tất cả…" xuất mọi Tài liệu của Hồ sơ, hộp chọn thư mục mở sẵn thư mục lần trước của Hồ sơ đó (`last_export_dir`)
- [x] Hồ sơ nhiều Tài liệu: "Đánh dấu Dữ liệu chuẩn" và "Mở Dữ liệu chuẩn" bị làm mờ, kèm lời giải thích

Kiểm tra:
- [x] Bản preview (`fakeBackend.ts`) có vài Hồ sơ và một Hồ sơ nhiều Tài liệu dùng chung Thực thể (seed sẵn, OCR giả chạy mọi tab)
- [ ] Soát trên bản preview (dev: `cd app && pnpm dev`, mở `/preview.html`), rồi người dùng kiểm tra tay trong app thật (tắt app rồi mở lại, Cmd+Q, kéo thả, Gỡ Tài liệu, Xoá Hồ sơ)

## Comments

- 2026-12-11, quyết định khi đặt ticket (grill với người dùng, ADR-0003):
  1. Tài liệu nào cũng thuộc một Hồ sơ; không còn mở lẻ một PDF.
  2. Màn đầu là danh sách Hồ sơ; mỗi lúc mở một Hồ sơ, mỗi Tài liệu một tab, nút về màn đầu.
  3. Tự lưu nên bỏ lời hỏi khi đóng (đảo quyết định 5 của ticket 06); thay bằng trạng thái xuất trên từng Tài liệu.
  4. Cột phải mặc định theo Tài liệu đang xem, chip "Cả Hồ sơ"; màn chi tiết nhóm Lần nhắc theo Tài liệu.
  5. × trên tab là Gỡ Tài liệu, có hỏi lại, không Hoàn tác được.
  6. Xuất tất cả nhớ thư mục lần trước của từng Hồ sơ.
- 2026-12-14, sửa lỗi mở Hồ sơ cũ treo ở "Đang chờ OCR": backend `open_case` trả `needs_ocr: false` cho Tài liệu đã có OCR trong kho (không xếp hàng, không bắn `ocr-finished` — đúng), nhưng frontend không đọc cờ này nên `ocrOf` rơi xuống `queued` mãi, DocumentView không tải Hồ sơ. Fix ở `showCase` (App.tsx): tab nào `needs_ocr === false` mà chưa có trạng thái thì đánh dấu `done` ngay; giữ nguyên trạng thái đã biết để không đè tab đang OCR dở (nhánh `already_open`). Không liên quan thay đổi ribbon Chưa chắc (dải đó không đụng luồng OCR).
