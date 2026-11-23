# 20: Che Tên gọi của Người

**What to build:** Người dùng chọn cách che Người cho từng Hồ sơ: **Che cả họ tên** (như trước đây: `Người #1`) hoặc **Che Tên gọi** (mặc định), chỉ che Tên gọi và để họ, tên đệm đọc được, kiểu Công văn 144/TANDTC-PC hướng dẫn Nghị quyết 03/2017/NQ-HĐTP ("Nguyễn Văn An" → "Nguyễn Văn A"). Ví dụ "Phạm Văn Bách" → "Phạm Văn B", "bị cáo Bách" → "bị cáo B". Chọn được ngay lúc Duyệt, Vùng che trên trang cập nhật ngay; mặc định lấy từ Cài đặt. Chỉ làm cho Loại Người (Tổ chức, Địa chỉ kiểu Nghị quyết 03 để sau).

**Blocked by:** None (can start immediately)

**Status:** in-progress

- [x] Mỗi Lần nhắc của Người: giữ những chữ đầu khớp với họ và tên đệm của Giá trị gốc (chịu lỗi OCR như khi tìm kiếm), che phần còn lại; không khớp được chữ nào thì che cả Lần nhắc. OCR tách Tên gọi ("Bá ch") thì che cả hai mảnh
- [x] Nhãn là chữ cái đầu của Tên gọi, viết hoa không dấu (Ánh, Ân → `A`; Đức → `D`; Ước → `U`); nhiều Người trùng chữ cái thì đánh số theo thứ tự xuất hiện (`B1`, `B2`); Người Giữ lại hoặc có Nhãn tuỳ chỉnh không chiếm chữ cái
- [x] Người có Nhãn tuỳ chỉnh luôn được Che cả họ tên
- [x] Lớp chữ của Bản đã che đọc ra "Phạm Văn B"; kiểm tra Rò rỉ giữ nguyên (vẫn tìm Giá trị gốc đầy đủ và chữ của từng Lần nhắc), có test bảo đảm "Phạm Văn B" không bị nhận là gần giống "Phạm Văn Bách"
- [x] Đổi cách che khi Duyệt Undo/Redo được; Cài đặt có cách che mặc định cho Hồ sơ mới mở
- [ ] Test ở engine (Vùng che, Nhãn, lớp chữ, Rò rỉ); phần giao diện kiểm tra tay

## Comments

- 2026-11-23, quyết định khi đặt ticket (grill với người dùng):
  - Chỉ che Tên gọi (chữ cuối); mọi chữ đứng trước giữ nguyên, kể cả tên đệm hai chữ ("Nguyễn Thị Minh B").
  - Dùng chữ cái đầu thật của Tên gọi (như ví dụ của Công văn 144), không dùng chữ cái theo thứ tự xuất hiện; trùng thì đánh số, vì Nhãn phải duy nhất trong Hồ sơ và Nghị quyết 03 đòi mã hoá "không trùng lặp".
  - Chữ cái bỏ hết dấu (người dùng chọn): "An" và "Ân" cùng là `A`, nên tính là trùng.
  - Chọn theo Hồ sơ, không theo từng Thực thể.
  - Không chắc phần nào là họ, tên đệm thì che nhiều hơn.
- Tham khảo: Nghị quyết 03/2017/NQ-HĐTP, Điều 7 (ví dụ thay cả họ tên: "ông Nguyễn Văn Huy" → "ông A"; tên tổ chức: "Công ty TNHH Bình Minh" → "Công ty TNHH B"); Công văn 144/TANDTC-PC ("Nguyễn Văn An" → "Nguyễn Văn A", theo bản tóm tắt; chưa đọc được toàn văn).
- 2026-11-23, trước khi làm: bỏ cờ của `cli redact` (lệnh này chỉ nhận các hình chữ nhật, không có Hồ sơ, Thực thể hay Nhãn). Test ở ba chỗ: `Case` (Nhãn, Vùng che, lớp chữ), xuất rồi kiểm tra Rò rỉ, Undo khi đổi cách che.
- Cách làm: cách che là thuộc tính của Hồ sơ (`Case::set_person_redaction`); `Case::redaction_plan` cắt mỗi Lần nhắc của Người còn phần bị che (module `case/given_name.rs`), nên trang khi Duyệt, Bản đã che và lớp chữ cùng theo; Undo/Redo có sẵn vì mỗi bước lưu nguyên Hồ sơ. Khớp họ, tên đệm chặt hơn lúc tìm (sai tối đa một ký tự, chỉ từ dài từ 4 chữ cái), nghiêng về che nhiều hơn. Mở Dữ liệu chuẩn giữ nguyên cách che của Hồ sơ.
- Giao diện: nhóm nút "Che Người: Cả họ tên | Tên gọi" ở đầu cột Thực thể (hiện khi OCR xong); mục "Cách che Người" trong Cài đặt cho Tài liệu mở sau. Đã xem trên bản xem trước (dữ liệu giả, Nhãn giả không đổi theo); Nhãn và Vùng che thật cần kiểm tra tay trong app.
- Sửa theo review:
  - Kiểm tra Rò rỉ báo nhầm với Tên gọi ngắn: "Nguyễn Văn A", "Nguyễn Văn A1" khớp gần đúng "Nguyễn Văn An" (từ 2–5 chữ cái được sai một ký tự, và `1` được coi như `l`). Giờ chỗ khớp có từ cuối là chữ cái đầu của chính Tên gọi (có thể kèm số) thì là Nhãn, không tính Rò rỉ; có test với An, Ân, Hà. Review bảo mật tự động chỉ ra bản đầu của ngoại lệ này áp cho chữ ở bất kỳ vị trí nào, có thể bỏ sót Rò rỉ thật ("L Văn An" khi OCR đọc "Lê" thành "L"): đã thu hẹp về đúng vị trí Tên gọi, có test.
  - Điều kiện "Người bị Che Tên gọi" gom về một chỗ, dùng chung cho Nhãn và Vùng che.
  - Ô Nhãn tuỳ chỉnh ghi "để trống: Nhãn tự động" (không còn "tự đánh số").
- Cố ý giữ:
  - Đã có Thực thể mang Nhãn tuỳ chỉnh "B" thì người duy nhất mang chữ B nhận "B1" (Nhãn phải duy nhất).
  - Dữ liệu chuẩn có Lần nhắc chỉ gồm họ, tên đệm ("Phạm Văn") thì `cli verify` vẫn tìm chữ đó và báo, vì ở Che Tên gọi họ, tên đệm cố ý để lộ; trường hợp hiếm.
  - `suggest`, `ocr_engine`, `person_redaction` (các lựa chọn lúc mở Tài liệu) chưa gom thành một kiểu.
  - Ngoại lệ Nhãn chữ cái của kiểm tra Rò rỉ không biết Hồ sơ có Che Tên gọi hay không (`cli verify` chỉ có Bản đã che và danh sách giá trị). Nếu ảnh để lộ cả họ tên mà OCR đọc Tên gọi thành đúng chữ cái đầu ("An" thành "A") thì ảnh không báo, nhưng lớp chữ (giữ nguyên chữ OCR gốc) vẫn báo.
- 2026-11-23, người dùng đổi mặc định sang Che Tên gọi: Cài đặt chưa chọn gì thì Hồ sơ mới mở Che Tên gọi; ai đã chọn Che cả họ tên trong Cài đặt thì giữ nguyên. `Case::new` của engine vẫn Che cả họ tên, vì `cli eval`, `cli verify` và test engine dựa vào Nhãn `Người #1`, còn app luôn truyền cách che lấy từ Cài đặt.
