# So sánh Tesseract và Apple Vision trên 6 Tài liệu mẫu

Ngày đo: 2026-11-23 (ticket 08). Máy: Apple M1, 8 nhân, macOS 26.6.2.

## Cách đo

- Bộ đo `hoso eval pdfs --ocr-engine <engine>`: Đề xuất và Lan truyền với mọi Loại thực thể, so với Dữ liệu chuẩn người dùng đánh dấu. Một Lần nhắc chuẩn là "đã che" khi Vùng che của Đề xuất phủ hết mọi dòng của nó. Một Đề xuất là "đúng" khi phần lớn Vùng che của nó nằm trong Vùng che chuẩn.
- Ba cấu hình:
  - Tesseract 5 `vie` (best), engine mặc định;
  - Apple Vision revision 3, chế độ accurate, tiếng Việt (`vi-VT`), không tự sửa chính tả, các dòng được xếp lại theo thứ tự đọc (phần đầu hai cột: hết cột trái rồi tới cột phải);
  - Apple Vision như trên nhưng có tự sửa chính tả theo từ điển (`usesLanguageCorrection`), đo trước khi xếp thứ tự đọc. Tuỳ chọn này đã bỏ khỏi code sau khi đo.
- Tốc độ: tổng thời gian dựng trang và OCR của 6 Tài liệu (44 trang) chia cho số trang. Mọi engine đều OCR song song theo trang.
- Chỉ ghi số tổng hợp. Không ghi nội dung Tài liệu.

## Kết quả

| | Tesseract | Apple Vision | Apple Vision, sửa chính tả |
|---|---|---|---|
| Người: độ phủ | 91,2% (515/565) | 91,9% (519/565) | 91,9% (519/565) |
| Người: độ chính xác | **96,8%** | 93,7% | 93,7% |
| Địa chỉ: độ phủ | **77,8%** (49/63) | 74,6% (47/63) | 74,6% (47/63) |
| Địa chỉ: độ chính xác | **93,2%** | 91,2% | 91,2% |
| Khu vực: độ phủ | **90,6%** | 87,5% | 87,5% |
| Tổng: độ phủ | **88,4%** (716/810) | 88,1% (714/810) | 88,1% (714/810) |
| Tổng: độ chính xác | **95,3%** | 92,5% | 92,6% |
| Tốc độ | 2,48 giây/trang | **0,47–0,65 giây/trang** | 1,15 giây/trang |

- Độ phủ gần như ngang nhau. Apple Vision che thêm được 4 Lần nhắc Người nhưng sót thêm 2 Địa chỉ và 3 Khu vực.
- Apple Vision có nhiều Đề xuất sai hơn: với Người là 34, so với 17 của Tesseract.
- Sửa chính tả không phủ thêm được gì mà chậm gần gấp đôi.
- Xếp lại thứ tự đọc hầu như không đổi số đo: trước khi xếp, Apple Vision đo được Người 92,0%, tổng 88,3% / 92,5%. Việc xếp chủ yếu để lớp chữ ẩn và phần tìm kiếm không nối nhầm dòng của hai cột.
- Apple Vision nhanh hơn Tesseract khoảng 4–5 lần (hai lần đo được 0,65 và 0,47 giây/trang).

## Lưu ý khi đọc số

- **So sánh nghiêng về Tesseract:**
  - Dữ liệu chuẩn được đánh dấu trên chữ Tesseract đọc ra, nên Vùng che chuẩn là khung chữ của Tesseract, ôm sát chữ.
  - Khung từ của Apple Vision cao bằng cả dòng: thừa ra tới khoảng 4pt so với nét chữ, và từ đầu dòng có khi thừa sang trái vài điểm. Vì vậy với Vision, "đã che" dễ đạt hơn còn "đúng" khó đạt hơn. Độ chính xác thấp hơn của Vision (92,5% so với 95,3%) một phần do cách chấm này, không hẳn do nó đọc sai.
  - Luật nhận diện (ticket 04, 15) được chỉnh trên chữ Tesseract, kể cả các kiểu lỗi OCR hay gặp của Tesseract.
- **Che lấn sang dòng bên cạnh:** khung của Vision cao bằng cả dòng, nên với văn bản dòng đơn, Vùng che từ Apple Vision có thể lấn lên dấu của chữ ở dòng dưới. Che thừa như vậy không làm lộ thông tin nhưng khó đọc chữ bên cạnh hơn.
- Chỉ có 6 Tài liệu, 44 trang. Chênh lệch vài Lần nhắc nằm trong mức dao động.

## Khuyến nghị

**Giữ Tesseract làm engine mặc định trên macOS.**
- Độ phủ hai engine ngang nhau.
- Tesseract phủ Địa chỉ tốt hơn, dù cách chấm đang có lợi cho Apple Vision. Địa chỉ đang là Loại yếu nhất, cần lên ≥95% ở ticket 16.
- Vùng che của Tesseract sát chữ hơn.

Apple Vision là lựa chọn trong Cài đặt khi cần OCR nhanh.

Ý tưởng cho ticket 16 (chưa đo): mỗi engine sót những chỗ khác nhau, nên gộp Đề xuất từ chữ của cả hai engine có thể nâng độ phủ Người. Đổi lại sẽ mất thêm thời gian OCR, và số Đề xuất sai có thể tăng. Muốn so công bằng hơn thì phải thu khung từ của Vision cho sát nét chữ.
