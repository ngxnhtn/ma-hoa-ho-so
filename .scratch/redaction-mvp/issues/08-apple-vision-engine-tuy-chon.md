# 08: Apple Vision là engine OCR tuỳ chọn trên macOS

**What to build:** Trên macOS, người dùng chọn được engine OCR trong cài đặt: Tesseract (mặc định) hoặc Apple Vision (revision 3, chế độ accurate, ngôn ngữ tiếng Việt). Apple Vision cắm vào qua cùng interface engine OCR. Dùng `cli eval` so sánh hai engine trên 6 file mẫu và ghi kết quả vào `docs/research/`.

**Blocked by:** 02, 03

**Status:** ready-for-agent

- [ ] Chuyển engine trong cài đặt; trên Windows tuỳ chọn này bị ẩn
- [ ] Apple Vision trả toạ độ ở mức từ, tương thích với tìm kiếm và Vùng che
- [ ] Ghi bảng so sánh độ phủ và tốc độ của hai engine; đề xuất có đổi engine mặc định trên macOS hay không
