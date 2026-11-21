# 05: Lan truyền và gom Thực thể

**What to build:** Từ các Thực thể đã biết (do luật đề xuất hoặc người dùng thêm), app tự tìm mọi Lần nhắc khác trong Tài liệu, so khớp mờ để chịu lỗi OCR. Quy tắc gom:
- Họ tên đầy đủ giống nhau sau chuẩn hoá thì là một Thực thể.
- Tên gọi ngắn ("bị cáo T") chỉ gán khi Hồ sơ có đúng **một** người mang tên gọi đó.
- Trường hợp mơ hồ thì gắn cờ Cần duyệt.

Người dùng gộp hoặc tách Thực thể trong màn Duyệt. Bấm vào một Thực thể thì mọi Lần nhắc của nó được tô sáng và có nút nhảy tới từng Lần nhắc.

**Blocked by:** 04

**Status:** ready-for-agent

- [ ] Có test cho từng tình huống: tên đầy đủ bị OCR sai dấu, tên gọi ngắn duy nhất, hai người trùng tên gọi (phải gắn Cần duyệt), cha mẹ trùng họ với bị cáo (không được gộp)
- [ ] Gộp/tách cập nhật Nhãn và Vùng che ngay
- [ ] Lần nhắc Cần duyệt được xếp lên đầu trong màn Duyệt
- [ ] `cli eval` đạt độ phủ ≥ 95% với Người và Địa chỉ trên 6 file mẫu (300dpi)
