# 25: Xoá hết chỗ che

**What to build:** Một thao tác đưa Hồ sơ của Tài liệu đang xem về như lúc vừa OCR xong, để che lại từ đầu. Hiện chỉ xoá được từng Thực thể, từng Vùng che; mà xoá rồi thì phần mềm nhớ chỗ đã xoá, nên bấm Đề xuất che lại gần như không che được gì. **Xoá hết chỗ che** bỏ mọi thứ đang che và quên luôn các chỗ đã xoá.

**Blocked by:** 24

**Status:** in-progress

Engine:
- [x] Bỏ mọi Thực thể (kể cả Giữ lại, có Tên nhãn tuỳ chỉnh), mọi Vùng che vẽ tay và Vùng che con dấu
- [x] Quên các Lần nhắc đã bỏ, chỗ đã Đề xuất con dấu, cờ Cần duyệt và các Lần nhắc đã xác nhận: Đề xuất che, Che đồng loạt lại che được ở đó. Tên nhãn đánh số lại từ `#1`
- [x] Giữ nguyên Cách che Người và chế độ đánh dấu Dữ liệu chuẩn
- [x] Là một bước Hoàn tác; Hoàn tác trả lại tất cả, kể cả các chỗ đã xoá
- [x] OCR chưa xong hay thất bại: chỉ xoá Vùng che vẽ tay

Giao diện:
- [x] Menu ⋯ có mục chữ đỏ "Xoá hết chỗ che…", cho Tài liệu đang xem. Mờ khi không còn Thực thể, Vùng che hay chỗ đã xoá nào
- [x] Bấm thì hỏi lại: "Xoá hết N Thực thể và M Vùng che trên Tài liệu này để làm lại? Có thể Hoàn tác." Chỉ còn chỗ đã xoá thì hỏi: "Quên các chỗ đã xoá để Đề xuất che che lại đủ? Có thể Hoàn tác."
- [x] Xoá xong không tự Đề xuất che

Kiểm tra:
- [x] Test ở engine: `Case` (xoá hết rồi Đề xuất che thì che đủ như Hồ sơ mới, kể cả chỗ từng xoá; Cần duyệt mất; Tên nhãn từ `#1`; Cách che Người, chế độ Dữ liệu chuẩn giữ nguyên), `ReviewState` (Vùng che vẽ tay, con dấu bị bỏ; Đề xuất con dấu lại đặt được chỗ cũ), `Review` (một bước Hoàn tác, Hoàn tác trả lại cả chỗ đã xoá; OCR chưa xong chỉ xoá Vùng che vẽ tay)
- [ ] Phần giao diện kiểm tra tay

## Comments

- 2026-12-11, quyết định khi đặt ticket (grill với người dùng):
  - Xoá hết, kể cả Thực thể Giữ lại: "làm lại" là về đúng lúc vừa OCR xong.
  - Quên các chỗ đã xoá, vì không quên thì Đề xuất che sau đó gần như không che gì.
  - Hoàn tác được và vẫn hỏi lại: một cú bấm nhầm mất cả buổi Duyệt, không phải ai cũng nhớ ⌘Z.
  - Chỉ Tài liệu đang xem, không có lệnh cho mọi tab (như Đề xuất che).
  - Giữ Cách che Người và chế độ Dữ liệu chuẩn: là cách làm việc người dùng đã chọn, không phải "cái đã che". Xoá hết xong thì Hồ sơ không còn Thực thể nên bật được Đánh dấu Dữ liệu chuẩn.
  - Tên "Xoá hết chỗ che…", tránh chữ "Làm lại" (đã là nút Redo). Không chọn "Xoá hết Vùng che" (Thực thể Giữ lại không có Vùng che mà vẫn bị xoá) hay "Bắt đầu che lại" (nghe như tự Đề xuất che).
  - Mục vẫn bấm được khi chỉ còn chỗ đã xoá (người dùng đã tự xoá từng Thực thể tới hết).
  - Popup Đề xuất che không thêm câu chỉ tới mục này (người dùng chọn không cần).
  - `GLOSSARY.md` thêm mục Xoá hết chỗ che; Đề xuất, Che đồng loạt ghi "chỗ đã xoá không đặt lại, cho tới khi Xoá hết chỗ che".
- 2026-12-11, cách làm:
  - `Case::clear` bỏ Thực thể, Cần duyệt, Lần nhắc đã xác nhận, Lần nhắc đã bỏ; giữ Cách che Người, chế độ Dữ liệu chuẩn. Mã Thực thể không đánh lại từ 1, để giao diện không nhầm Thực thể mới với mã cũ còn giữ (Thực thể đang chọn, "Thêm vào" gần đây); Tên nhãn vẫn đánh lại từ `#1` vì tính theo thứ tự xuất hiện.
  - `ReviewState::clear` gọi `Case::clear` (khi có Hồ sơ), bỏ Vùng che vẽ tay, con dấu và quên chỗ đã Đề xuất con dấu. `ReviewState::can_clear` cho giao diện biết còn gì để xoá (kể cả chỉ còn chỗ đã xoá), qua `CaseView.can_clear`; tính bằng cách so trạng thái với bản đã `clear`, để thứ cần quên thêm sau này không bị sót.
  - Lệnh Tauri `clear` chạy qua `change`, nên là một bước Hoàn tác như mọi thao tác Duyệt.
  - Giao diện: mục cuối menu ⋯ (sau Dữ liệu chuẩn), chữ đỏ, mờ khi `can_clear` sai hoặc đang Đề xuất che. Hỏi lại bằng `ask` với nút "Xoá hết" / "Huỷ" (câu "Quên các chỗ đã xoá…" thì nút "Quên"); xong thì thanh trạng thái báo "Đã xoá hết chỗ che (⌘Z để Hoàn tác)".
  - Test: `Case` (Đề xuất che lại sau khi xoá ra đúng như Hồ sơ mới; Lần nhắc đã xác nhận lại Cần duyệt; giữ chế độ Dữ liệu chuẩn), `Review` (một bước Hoàn tác trả lại đúng như trước; con dấu đã xoá được Đề xuất lại; bấm được khi chỉ còn chỗ đã xoá; OCR chưa xong; bật Dữ liệu chuẩn được sau khi xoá). Đã thử bỏ từng dòng quên trong `clear`: mỗi dòng đều có test hỏng.
  - Preview (`fakeBackend`) có lệnh `clear`; Đề xuất che sau đó lại che các Thực thể giả đã xoá. Sửa kèm: mock `plugin:dialog|message` trả `true`, mà `ask` bản mới so kết quả với nhãn nút đồng ý, nên mọi hộp hỏi lại trong preview (cả Dữ liệu chuẩn) đều thành Huỷ. Giờ trả về nhãn nút đồng ý. App thật không bị.
  - Đã xem trên preview: mục hiện cuối menu, bấm thì trang trống, Hoàn tác sáng, Cách che Người giữ nguyên, mục mờ đi và "Đánh dấu Dữ liệu chuẩn" bật được.
- Sửa theo review: `can_clear` tính từ `clear` (trước liệt kê lại từng trường, dễ lệch); nút "Quên" cho câu chỉ còn chỗ đã xoá; Đề xuất che trong preview che lại sau Xoá hết chỗ che.
- Cố ý để như vậy:
  - Câu hỏi lại giữ chữ "để làm lại" như người dùng đã chốt, dù glossary tránh gọi thao tác này là "làm lại" (ở đây là động từ trong câu, không phải tên thao tác).
  - Kết quả đang hiện trong Tìm để che không tự làm mới khi Hồ sơ đổi: sau Xoá hết chỗ che vẫn ghi "đã thuộc Thực thể khác" cho tới khi tìm lại. Lỗi có từ trước (xoá, gộp, Hoàn tác cũng vậy), để ticket riêng nếu cần.
  - Phần giao diện cần kiểm tra trong app thật: preview không Hoàn tác thật nên không chứng minh được Hoàn tác trả lại tất cả.
