# 08: Apple Vision là engine OCR tuỳ chọn trên macOS

**What to build:** Trên macOS, người dùng chọn được engine OCR trong cài đặt: Tesseract (mặc định) hoặc Apple Vision (revision 3, chế độ accurate, ngôn ngữ tiếng Việt). Apple Vision cắm vào qua cùng interface engine OCR. Dùng `cli eval` so sánh hai engine trên 6 file mẫu và ghi kết quả vào `docs/research/`.

**Blocked by:** 02, 03

**Status:** done (chờ kiểm tra tay)

- [x] Chuyển engine trong cài đặt; trên Windows tuỳ chọn này bị ẩn
- [x] Apple Vision trả toạ độ ở mức từ, tương thích với tìm kiếm và Vùng che
- [x] Ghi bảng so sánh độ phủ và tốc độ của hai engine; đề xuất có đổi engine mặc định trên macOS hay không

## Comments

- 2026-11-22, quyết định trước khi làm: test ở một chỗ (Apple Vision đọc ảnh chữ tiếng Việt tự vẽ, đúng từ, đúng dòng, khung trùm chữ); Cài đặt và việc ẩn trên Windows kiểm tra tay. Đo cả bật và tắt "sửa chính tả" của Vision rồi chọn.
- Cách làm: `engine::AppleVision` gọi Vision qua `objc2-vision` (Zlib/Apache/MIT). Vision trả chữ theo dòng; khung từng từ lấy bằng khung của đoạn chữ ứng với từ đó. Mã ngôn ngữ tiếng Việt lấy theo danh sách Vision báo hỗ trợ. Khung của Vision không ôm khít chữ (Apple ghi rõ): trùm chữ, thừa tới ~4pt, nên test kiểm tra "trùm kín, thừa không quá 4pt" thay vì "sát chữ" như Tesseract.
- CLI: `--ocr-engine tesseract|vision|vision-corrected`; mỗi engine lưu kết quả OCR riêng (`.ocr.json`, `.vision.ocr.json`, `.vision-corrected.ocr.json`); eval in thời gian OCR mỗi trang.
- Số đo (6 file mẫu, 44 trang, Apple M1), chi tiết ở `docs/research/so-sanh-tesseract-va-apple-vision.md`:
  - Tesseract: Người 91,2% / chính xác 96,8%; Địa chỉ 77,8%; tổng 88,4% / 95,3%; 2,48 giây/trang.
  - Apple Vision: Người 92,0% / 93,7%; Địa chỉ 74,6%; tổng 88,3% / 92,5%; 0,65 giây/trang.
  - Apple Vision sửa chính tả: như trên (tổng 88,1% / 92,6%) nhưng 1,15 giây/trang, nên app không bật.
- Đề xuất: giữ Tesseract mặc định trên macOS; Apple Vision là lựa chọn khi cần nhanh.
