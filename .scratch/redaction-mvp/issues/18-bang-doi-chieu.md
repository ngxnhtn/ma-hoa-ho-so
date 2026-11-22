# 18: Bảng đối chiếu

**What to build:** Nút "Xuất bảng đối chiếu…" xuất Bảng đối chiếu của Tài liệu đang xem ra file `.xlsx` hoặc `.csv` (chọn theo đuôi file trong hộp lưu; CSV có BOM UTF-8 để Excel đọc đúng tiếng Việt). "Xuất tất cả…" xuất kèm bảng của từng Tài liệu cạnh Bản đã che. Bảng đối chiếu không bao giờ nhúng vào Bản đã che.

**Blocked by:** 06

**Status:** bỏ (wontfix)

- [ ] Cột: Nhãn, Loại, Tên loại, Giá trị gốc, Giữ lại, Số Lần nhắc; thứ tự như danh sách Thực thể
- [ ] Thực thể Giữ lại vẫn có dòng, cột Nhãn để trống
- [ ] File XLSX và CSV mở được trong Excel với đúng chữ tiếng Việt
- [ ] Kiểm tra rò rỉ: Bản đã che xuất cùng lúc không chứa giá trị gốc nào từ bảng

## Comments

- 2026-11-22: người dùng quyết định bỏ ticket này: không xuất Bảng đối chiếu. Bảng chứa toàn bộ Giá trị gốc dạng chữ thường, không cần thì không tạo ra cho an toàn.
