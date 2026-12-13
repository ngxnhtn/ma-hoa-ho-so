# 31: Lưu Hồ sơ trong app

**What to build:** Hiện đóng app là mất hết công Duyệt, và mở lại phải OCR lại từ đầu. Ticket này lưu mọi Hồ sơ trong app (một file SQLite ở thư mục dữ liệu của app, không xuất file Hồ sơ riêng), tự lưu sau mỗi thay đổi, để lần sau bật lên chọn Hồ sơ cũ là làm tiếp được ngay, kể cả khi file PDF gốc đã bị chuyển chỗ hay xoá (ADR-0003). Chỉ làm phần lưu trữ và lệnh backend; màn đầu ở ticket 32.

**Blocked by:** 30

**Status:** in-progress (còn kiểm tra tay mở app thật với kho đã có Hồ sơ)

Kho:
- [x] Một file SQLite trong thư mục dữ liệu của app (`rusqlite`, MIT; SQLite là public domain, hợp ADR-0002). Có số phiên bản lược đồ, để bản app sau đọc được kho cũ (`engine::store::Store`, `SCHEMA_VERSION`)
- [x] Ghi theo giao dịch: tắt app hay mất điện giữa chừng không làm hỏng kho, mở lại thấy trạng thái của lần lưu trọn vẹn gần nhất (`set_ocr`, `set_review`, `save_case` ghi trong transaction)

Hồ sơ:
- [x] Tạo Hồ sơ (tên do người dùng đặt; không bắt tên phải khác nhau), đổi tên, xoá. Xoá Hồ sơ xoá sạch bản sao PDF, kết quả OCR và trạng thái Duyệt của nó (`create_case`, `rename_case`, `delete_case`)
- [x] Liệt kê Hồ sơ, mới sửa lên đầu: tên, số Tài liệu, ngày sửa gần nhất, số chỗ Chưa chắc còn lại (`list_cases`)

Tài liệu:
- [x] Thêm Tài liệu: chép nội dung PDF vào kho; file gốc không bị đụng tới (`add_document`, `document_pdf`)
- [x] PDF đã có trong Hồ sơ (cùng nội dung, nhận theo mã băm, không theo đường dẫn) thì không thêm lần nữa mà trả về Tài liệu đã có; cùng PDF ở Hồ sơ khác thì vẫn thêm, mỗi Hồ sơ một bản sao
- [x] Lưu kết quả OCR của từng Tài liệu; mở lại Hồ sơ không OCR lại. Tài liệu chưa OCR xong khi tắt app thì OCR lại từ đầu lúc mở Hồ sơ (`set_ocr`, `open_case.ocr == None`)
- [x] Gỡ Tài liệu xoá bản sao PDF và kết quả OCR của nó khỏi kho (`remove_document`)

Tự lưu:
- [x] Mọi thay đổi được lưu ngay: mỗi bước Duyệt (kể cả Hoàn tác, Làm lại), Vùng che vẽ tay, Cách che Người, đổi tên Hồ sơ. Không lưu lịch sử Hoàn tác (backend: `change`/`undo`/`redo`/`suggest`/`set_marking_ground_truth` và xong OCR đều gọi `persist`/`persist_ocr`; `Review::from_state` mở lại với lịch sử trống)
- [x] Mỗi Tài liệu nhớ lần xuất gần nhất, để biết Chưa xuất / Đã xuất / Đã sửa sau lần xuất (dùng phần engine của ticket 30). Mỗi Hồ sơ nhớ thư mục xuất lần trước (`set_exported` + `set_export_dir` trong `export_redacted`/`export_reference_table`; đọc qua lệnh `export_status`)

Mở lại:
- [x] Mở một Hồ sơ dựng lại đủ các Tài liệu, Thực thể, Lần nhắc, Vùng che, chỗ đã xoá, chỗ Chưa chắc, Cách che Người như lúc đóng (`open_case` + lệnh `reopen_case`; backend hiện một Hồ sơ một Tài liệu một tab — Hồ sơ nhiều Tài liệu mở nhiều tab ở ticket 32)

Kiểm tra:
- [x] Test engine: lưu rồi mở lại ra đúng Hồ sơ (so từng phần); xoá Hồ sơ thì kho không còn dữ liệu nào của nó; thêm trùng PDF trong một Hồ sơ và ở hai Hồ sơ; Tài liệu OCR dở được OCR lại; Gỡ Tài liệu xoá bản sao; kho cũ hơn đọc được (theo số phiên bản lược đồ) (`engine/tests/store.rs`, `case_json.rs`, `review_json.rs`)
- [ ] Test backend: mở app thật với kho đã có Hồ sơ

## Comments

- 2026-12-11, quyết định khi đặt ticket (grill với người dùng, ADR-0003):
  1. Lưu trong app, không xuất file Hồ sơ riêng.
  2. Chép bản sao PDF vào kho, lưu kết quả OCR và toàn bộ trạng thái Duyệt; không lưu lịch sử Hoàn tác.
  3. Tự lưu mọi thay đổi, không có nút Lưu.
  4. Không mã hoá kho: dựa vào mã hoá ổ đĩa của hệ điều hành; Xoá Hồ sơ xoá sạch.
  5. Trùng PDF nhận theo nội dung; một PDF được nằm ở nhiều Hồ sơ.
  6. Tắt app giữa lúc OCR thì lần sau OCR lại Tài liệu đó từ đầu.
