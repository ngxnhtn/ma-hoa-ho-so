# 20: Che Tên gọi của Người

**What to build:** Người dùng chọn cách che Người cho từng Hồ sơ: **Che cả họ tên** (mặc định, như hiện nay: `Người #1`) hoặc **Che Tên gọi**, chỉ che Tên gọi và để họ, tên đệm đọc được, kiểu Công văn 144/TANDTC-PC hướng dẫn Nghị quyết 03/2017/NQ-HĐTP ("Nguyễn Văn An" → "Nguyễn Văn A"). Ví dụ "Phạm Văn Bách" → "Phạm Văn B", "bị cáo Bách" → "bị cáo B". Chọn được ngay lúc Duyệt, Vùng che trên trang cập nhật ngay; mặc định lấy từ Cài đặt. Chỉ làm cho Loại Người (Tổ chức, Địa chỉ kiểu Nghị quyết 03 để sau).

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Mỗi Lần nhắc của Người: giữ những chữ đầu khớp với họ và tên đệm của Giá trị gốc (chịu lỗi OCR như khi tìm kiếm), che phần còn lại; không khớp được chữ nào thì che cả Lần nhắc. OCR tách Tên gọi ("Bá ch") thì che cả hai mảnh
- [ ] Nhãn là chữ cái đầu của Tên gọi, viết hoa không dấu (Ánh, Ân → `A`; Đức → `D`; Ước → `U`); nhiều Người trùng chữ cái thì đánh số theo thứ tự xuất hiện (`B1`, `B2`); Người Giữ lại hoặc có Nhãn tuỳ chỉnh không chiếm chữ cái
- [ ] Người có Nhãn tuỳ chỉnh luôn được Che cả họ tên
- [ ] Lớp chữ của Bản đã che đọc ra "Phạm Văn B"; kiểm tra Rò rỉ giữ nguyên (vẫn tìm Giá trị gốc đầy đủ và chữ của từng Lần nhắc), có test bảo đảm "Phạm Văn B" không bị nhận là gần giống "Phạm Văn Bách"
- [ ] Đổi cách che khi Duyệt Undo/Redo được; Cài đặt có cách che mặc định cho Hồ sơ mới mở
- [ ] Test ở engine (Vùng che, Nhãn, lớp chữ, Rò rỉ); phần giao diện kiểm tra tay

## Comments

- 2026-11-23, quyết định khi đặt ticket (grill với người dùng):
  - Chỉ che Tên gọi (chữ cuối); mọi chữ đứng trước giữ nguyên, kể cả tên đệm hai chữ ("Nguyễn Thị Minh B").
  - Dùng chữ cái đầu thật của Tên gọi (như ví dụ của Công văn 144), không dùng chữ cái theo thứ tự xuất hiện; trùng thì đánh số, vì Nhãn phải duy nhất trong Hồ sơ và Nghị quyết 03 đòi mã hoá "không trùng lặp".
  - Chữ cái bỏ hết dấu (người dùng chọn): "An" và "Ân" cùng là `A`, nên tính là trùng.
  - Chọn theo Hồ sơ, không theo từng Thực thể.
  - Không chắc phần nào là họ, tên đệm thì che nhiều hơn.
- 2026-11-23, trước khi làm: bỏ cờ của `cli redact` (lệnh này chỉ nhận các hình chữ nhật, không có Hồ sơ, Thực thể hay Nhãn). Test ở ba chỗ: `Case` (Nhãn, Vùng che, lớp chữ), xuất rồi kiểm tra Rò rỉ, Undo khi đổi cách che.
- Tham khảo: Nghị quyết 03/2017/NQ-HĐTP, Điều 7 (ví dụ thay cả họ tên: "ông Nguyễn Văn Huy" → "ông A"; tên tổ chức: "Công ty TNHH Bình Minh" → "Công ty TNHH B"); Công văn 144/TANDTC-PC ("Nguyễn Văn An" → "Nguyễn Văn A", theo bản tóm tắt; chưa đọc được toàn văn).
