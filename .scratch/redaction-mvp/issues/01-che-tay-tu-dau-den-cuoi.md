# 01: Che tay từ đầu đến cuối

**What to build:** Người dùng mở một Tài liệu (PDF scan) trong app, xem từng trang, vẽ Vùng che bằng tay, rồi xuất Bản đã che. Đây là lát mỏng nhất đi qua đủ các tầng: Cargo workspace gồm `engine` (Rust thuần, không phụ thuộc Tauri), `cli` và `app` (Tauri + React). Mỗi trang được dựng thành **một ảnh**, gộp cả nền JPEG lẫn các mask CCITT của PDF dạng MRC, bằng pdfium-render. Bản đã che là PDF **mới** chỉ gồm ảnh, tô đặc pixel tại Vùng che, không sao chép object hay metadata nào từ file gốc (ADR-0001). Không dùng phụ thuộc AGPL/GPL (ADR-0002).

**Blocked by:** None (can start immediately)

**Status:** done (chờ kiểm tra tay trên app)

- [ ] App mở được cả 6 file trong `pdfs/` và hiển thị đúng mọi trang (chữ ở lớp mask hiện đủ)
- [ ] Vẽ, di chuyển, đổi kích thước, xoá Vùng che trên trang
- [ ] Xuất `<tên gốc>_da-che.pdf` vào thư mục người dùng chọn; giữ độ phân giải gốc, ảnh màu JPEG
- [ ] `cli redact <pdf> --regions <json>` cho cùng kết quả mà không cần giao diện
- [ ] Test: Bản đã che không chứa object ảnh/mask/metadata nào của file gốc; pixel trong Vùng che là màu đặc
- [ ] Giao diện tiếng Việt
