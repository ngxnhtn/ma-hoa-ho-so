# 19: Gợi ý Thực thể khớp gần đúng khi bôi đen chữ

**What to build:** Trong menu hiện ra khi bôi đen chữ trên trang, danh sách "Thêm vào" gợi ý đúng Thực thể cần gắn. Vừa mở menu, Thực thể giống chữ vừa bôi đen nhất đứng đầu, kể cả khi OCR đọc lệch ("Nguyên Văn Hủng" → "Người #1 — Nguyễn Văn Hùng"); không giống Thực thể nào thì xếp theo Thực thể vừa dùng như trước. Ô lọc luôn hiện, khớp gần đúng trên Nhãn và Giá trị gốc. Khớp sát nhất xếp trên; khớp ngang nhau thì Thực thể vừa dùng xếp trên.

**Blocked by:** None (can start immediately)

**Status:** done (chờ kiểm tra tay)

- [x] Khớp không dấu: "nguyen van hung" ra "Nguyễn Văn Hùng"
- [x] Khớp khi sai một ký tự mỗi từ (lỗi gõ, lỗi OCR): "Nguyen Van Hong"; từ dưới 4 chữ cái và con số phải khớp đúng
- [x] Khớp đầu từ ("ng v hung") và chữ cái đầu ("nvh")
- [x] Gõ riêng Tên gọi ("Hùng") ra mọi người có tên đó, đúng dấu xếp trước
- [x] Thứ tự: khớp đúng trên khớp đầu từ, khớp đầu từ trên khớp sai ký tự; chữ không liên quan không khớp
- [x] Test ở engine (chấm độ giống); phần nối vào menu kiểm tra tay

## Comments

- 2026-11-22: người dùng yêu cầu; chốt phạm vi chỉ menu "Thêm vào" khi bôi đen chữ. Các ô chọn "Thực thể có sẵn" và "Gộp vào" để sau nếu cần.
- Cách làm: chữ gõ lọc khớp Nhãn và Giá trị gốc theo đủ kiểu (trùng, chứa, đầu từ, chữ cái đầu, sai một ký tự). Chữ bôi đen chỉ khớp Giá trị gốc và phải gần như trùng: cùng các từ, là một phần ("Hùng"), chứa trọn ("bị cáo Nguyễn Văn Hùng", "sinh năm 1985"), hoặc cùng các từ nhưng sai một ký tự mỗi từ.
- Sửa theo review:
  - Sai ký tự quá lỏng ("Trường" ra "Phương", "1986" ra "1985", "Hồ Văn An" ra "Võ Văn Anh"): giờ mỗi từ sai nhiều nhất một ký tự, chỉ với từ từ 4 chữ cái và không có chữ số.
  - Chữ bôi đen khớp cả đầu từ và chữ cái đầu ("Nam" ra "Nguyễn Anh Minh"), đẩy Thực thể vừa dùng xuống: tách hai kiểu so như trên.
  - Bôi đen cả cụm có tên bên trong ("bị cáo …") không ra gì: thêm kiểu "chứa trọn".
  - Ô lọc tự giành con trỏ mỗi lần bôi đen (mất chữ đang bôi đen trên trang, Cmd+C không chạy): bỏ tự giành con trỏ.
  - Bỏ Enter để thêm vào Thực thể đầu tiên (không được yêu cầu, dễ gắn nhầm khi danh sách chưa cập nhật).
  - "Không có Thực thể nào khớp" chỉ hiện khi đã có kết quả cho đúng chữ đang gõ.
- Cố ý giữ: khi menu vừa mở, danh sách hiện theo Thực thể vừa dùng rồi xếp lại ngay khi có kết quả (vài mili giây). Gõ một từ 4 chữ cái trở lên vẫn ra tên lệch một ký tự ("Bình" ra "Minh"), xếp cuối.
