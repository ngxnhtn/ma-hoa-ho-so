# 03: Người chờ (ghi tên trước, thêm PDF sau)

**What to build:** Người dùng ghi trước họ tên kèm vai trò trong thẻ Người ngay cả khi Hồ sơ chưa có Tài liệu nào chứa người đó; mỗi lần thêm Tài liệu, tên nào trúng văn bản (đúng luật Che đồng loạt: khớp nguyên giá trị, không dấu, chịu lỗi OCR, Tên gọi) thì tự nở thành Thực thể mang vai trò đã ghi. Tên chưa trúng nằm danh sách chờ riêng, hiện rõ là chưa thấy ở Tài liệu nào, tắt app mở lại vẫn còn.

**Blocked by:** 02 (Vai trò của Người).

**Status:** ready-for-agent

- [ ] Form ghi tên + vai trò trong thẻ Người, dùng được khi Hồ sơ chưa có Tài liệu nào
- [ ] Thêm PDF có nhắc người đã ghi (kể cả chỉ nhắc Tên gọi, hoặc OCR lệch dấu) thì Thực thể tự nở đúng vai trò, không trùng lặp khi thêm nhiều Tài liệu
- [ ] Người chưa trúng nằm danh sách chờ riêng, nêu rõ chưa thấy ở Tài liệu nào; không rớt vào danh sách Thực thể, không bị luật Thực thể rỗng tự bỏ
- [ ] Tắt app mở lại giữa chừng (có người đã nở, có người còn chờ) thì trạng thái giữ nguyên
