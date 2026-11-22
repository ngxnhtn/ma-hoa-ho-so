# 16: Bắt Địa chỉ và họ tên OCR lệch trong thân bài

**What to build:** Nâng độ phủ của Đề xuất và Lan truyền với Người và Địa chỉ lên mục tiêu ticket 05 để lại (≥ 95%), không làm tụt độ chính xác. Chỗ còn sót sau ticket 05 (xem mục Số đo của ticket 05):

- Người: họ tên hai, ba chữ trong thân bài bị OCR đọc lệch quá ngưỡng chịu lỗi; dạng hai chữ cuối của họ tên ("Văn Hùng"); người chỉ được nêu tên sau chữ ký hoặc chức danh.
- Địa chỉ: địa chỉ trong thân bài ngắt nhiều dòng, hoặc không có chữ chỉ cấp ("tại quán X, số 5 …"). Đây là việc của luật nhận diện; Lan truyền không giúp vì địa chỉ hiếm khi lặp nguyên văn.

Trước khi chỉnh: người dùng đánh dấu lại dữ liệu chuẩn của 20260605151250 (đã bỏ "Tự đề xuất khi mở", nên không còn Lan truyền), rồi đo lại để có mốc.

**Blocked by:** 05

**Status:** ready-for-agent

- [ ] `hoso eval pdfs` đạt độ phủ ≥ 95% với Người và với Địa chỉ trên 6 file mẫu (300dpi)
- [ ] Độ chính xác của Người và Địa chỉ không thấp hơn mốc đo lại ở đầu ticket
- [ ] Mỗi luật mới có test bằng văn bản giả; chỗ còn sót được ghi lý do trong mục Số đo
