# 19: Gợi ý Thực thể khớp gần đúng khi bôi đen chữ

**What to build:** Trong menu hiện ra khi bôi đen chữ trên trang, danh sách "Thêm vào" gợi ý đúng Thực thể cần gắn. Vừa mở menu, Thực thể giống chữ vừa bôi đen nhất đứng đầu, kể cả khi OCR đọc lệch ("Nguyên Văn Hủng" → "Người #1 — Nguyễn Văn Hùng"); không giống Thực thể nào thì xếp theo Thực thể vừa dùng như trước. Ô lọc luôn hiện, khớp gần đúng trên Nhãn và Giá trị gốc. Khớp sát nhất xếp trên; khớp ngang nhau thì Thực thể vừa dùng xếp trên.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Khớp không dấu: "nguyen van hung" ra "Nguyễn Văn Hùng"
- [ ] Khớp khi sai một ký tự mỗi từ (lỗi gõ, lỗi OCR): "Nguyen Van Hong"
- [ ] Khớp đầu từ ("ng v hung") và chữ cái đầu ("nvh")
- [ ] Gõ riêng tên ("Hùng") ra mọi người có tên đó, đúng dấu xếp trước
- [ ] Thứ tự: khớp đúng trên khớp đầu từ, khớp đầu từ trên khớp sai ký tự; chữ không liên quan không khớp
- [ ] Test ở engine (chấm độ giống); phần nối vào menu kiểm tra tay

## Comments

- 2026-11-22: người dùng yêu cầu; chốt phạm vi chỉ menu "Thêm vào" khi bôi đen chữ. Các ô chọn "Thực thể có sẵn" và "Gộp vào" để sau nếu cần.
