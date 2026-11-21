# 03: Dữ liệu chuẩn, bộ đo và kiểm tra rò rỉ

**What to build:** Định dạng ground truth gồm các Thực thể, Loại thực thể và Lần nhắc (trang + bbox) cho mỗi Tài liệu, lưu cục bộ cạnh `pdfs/` và **không commit**. Tạo bản nháp ground truth cho 6 file mẫu để người dùng (luật sư) duyệt. `cli eval` so đề xuất tự động với ground truth, báo độ phủ (recall) và độ chính xác theo từng Loại thực thể. `cli verify <bản đã che> <hồ sơ>` chạy OCR lại trên Bản đã che, tìm giá trị gốc của mọi Thực thể bị che (khớp mờ, bỏ qua dấu) và báo mọi chỗ tìm thấy.

**Blocked by:** 02

**Status:** done

- [x] Dữ liệu chuẩn cho 6 Tài liệu đã được người dùng duyệt (2026-11-22; một Tài liệu còn Khu vực kiểu cũ, xem ticket 15)
- [x] `cli eval` in bảng độ phủ/độ chính xác theo Loại; chạy được trên cả thư mục
- [x] `cli verify` trả mã lỗi khác 0 khi tìm thấy rò rỉ, có test với một file cố ý che thiếu
- [x] Không có dữ liệu thật nào bị đưa vào git
