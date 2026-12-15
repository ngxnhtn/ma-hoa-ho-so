# 03: Người chờ (ghi tên trước, thêm PDF sau)

**What to build:** Người dùng ghi trước họ tên kèm vai trò trong thẻ Người ngay cả khi Hồ sơ chưa có Tài liệu nào chứa người đó; mỗi lần thêm Tài liệu, tên nào trúng văn bản (đúng luật Che đồng loạt: khớp nguyên giá trị, không dấu, chịu lỗi OCR, Tên gọi) thì tự nở thành Thực thể mang vai trò đã ghi. Tên chưa trúng nằm danh sách chờ riêng, hiện rõ là chưa thấy ở Tài liệu nào, tắt app mở lại vẫn còn.

**Blocked by:** 02 (Vai trò của Người).

**Status:** done

- [x] Form ghi tên + vai trò trong thẻ Người, dùng được khi Hồ sơ chưa có Tài liệu nào
- [x] Thêm PDF có nhắc người đã ghi (kể cả chỉ nhắc Tên gọi, hoặc OCR lệch dấu) thì Thực thể tự nở đúng vai trò, không trùng lặp khi thêm nhiều Tài liệu
- [x] Người chưa trúng nằm danh sách chờ riêng, nêu rõ chưa thấy ở Tài liệu nào; không rớt vào danh sách Thực thể, không bị luật Thực thể rỗng tự bỏ
- [x] Tắt app mở lại giữa chừng (có người đã nở, có người còn chờ) thì trạng thái giữ nguyên

## Comments

- 2026-12-15, xong ticket 03: engine `WantedPerson` + add/remove/wanted, nở qua Thực thể tạm + `propagate()` (snapshot/restore khi không trúng), `check_wanted` trong add_document/set_document_text/add_wanted/catch_up, `clear` xoá cả chờ; Tauri 2 lệnh tab-scoped + 3 lệnh case-scoped (dùng khi 0 Tài liệu); frontend `WantedList` trong thẻ Người và màn chào Hồ sơ trống; fake giả lập; glossary Xoá hết ghi thêm danh sách chờ.
- Review 2 trục: Standards 3 cứng (catch_up thiếu check, clear/can_clear quên wanted, remove/add lệch chuẩn hoá) + Spec (thiếu test Tên gọi/không dấu, flow 0 Tài liệu, store lẫn lộn, catch_up) đều đã sửa, có test chứng minh. Giữ: fold-to-existing, nút Bỏ chờ, cổng marking, preset, client check `===` (engine `fold` là chuẩn), fake không mô phỏng nở.
- Kiểm tra: `cargo test -p engine` xanh toàn bộ (32 suites, gồm `wanted` 13 test + store round-trip lẫn lộn); `cargo check -p hoso-app`, `tsc`, `vite build` đạt; render tĩnh WantedList đúng cả hai trạng thái.
- 2026-12-15, rà soát tiêu chí: 13 test `wanted` (nở ngay, chờ rồi nở khi thêm Tài liệu/OCR xong, Tên gọi riêng, không dấu, OCR lệch dấu `Khuât`→`Khuất`, không trùng khi nhiều Tài liệu, trùng/trống/xoá, Thực thể có sẵn nhận vai trò, Dữ liệu chuẩn không nở, rollback khi không trúng, undo, JSON cũ) + `store` round-trip lẫn lộn đều xanh; `WantedList` trong thẻ Người và màn chào Hồ sơ trống (lệnh case-scoped), nhãn "Chưa thấy trong Tài liệu nào"; `cargo test`, `cargo check`, `tsc`, `vite build` đạt. Bổ sung assertion OCR lệch dấu khi rà soát.
