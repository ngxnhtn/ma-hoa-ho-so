# So sánh Tesseract và Apple Vision trên 6 file mẫu

Ngày đo: 2026-11-23 (ticket 08). Máy: Apple M1, 8 nhân, macOS 26.6.2.

## Cách đo

- Bộ đo `hoso eval pdfs --ocr-engine <engine>`: Đề xuất và Lan truyền với mọi Loại thực thể, so với dữ liệu chuẩn người dùng đánh dấu. Một Lần nhắc chuẩn là "đã che" khi Vùng che của Đề xuất phủ hết mọi dòng của nó, nên cách chấm không phụ thuộc chữ OCR đọc ra.
- Ba cấu hình:
  - Tesseract 5 `vie` (best), engine mặc định;
  - Apple Vision revision 3, chế độ accurate, tiếng Việt (`vi-VT`), không tự sửa chính tả;
  - Apple Vision như trên, có tự sửa chính tả theo từ điển (`usesLanguageCorrection`).
- Tốc độ: tổng thời gian dựng trang và OCR của 6 Tài liệu (44 trang) chia cho số trang. Mọi engine đều OCR song song theo trang.
- Chỉ ghi số tổng hợp. Không ghi nội dung Tài liệu.

## Kết quả

| | Tesseract | Apple Vision | Apple Vision, sửa chính tả |
|---|---|---|---|
| Người: độ phủ | 91,2% (515/565) | **92,0%** (520/565) | 91,9% (519/565) |
| Người: độ chính xác | **96,8%** | 93,7% | 93,7% |
| Địa chỉ: độ phủ | **77,8%** (49/63) | 74,6% (47/63) | 74,6% (47/63) |
| Địa chỉ: độ chính xác | **93,2%** | 91,2% | 91,2% |
| Khu vực: độ phủ | **90,6%** | 87,5% | 87,5% |
| Tổng: độ phủ | **88,4%** (716/810) | 88,3% (715/810) | 88,1% (714/810) |
| Tổng: độ chính xác | **95,3%** | 92,5% | 92,6% |
| Tốc độ | 2,48 giây/trang | **0,65 giây/trang** | 1,15 giây/trang |

- Độ phủ gần như ngang nhau: Apple Vision che thêm được 5 Lần nhắc Người nhưng sót thêm 2 Địa chỉ và 3 Khu vực.
- Apple Vision đề xuất thừa nhiều hơn: Người có 34 đề xuất sai so với 17 của Tesseract.
- Sửa chính tả không phủ thêm được gì mà chậm gần gấp đôi, nên app dùng Apple Vision không sửa chính tả.
- Apple Vision nhanh hơn Tesseract khoảng 4 lần.
- Khung từ của Vision không ôm khít chữ, thừa ra tới khoảng 4pt (đo trên ảnh test chữ 14pt). Che như vậy rộng hơn một chút, không hở chữ.

## Lưu ý khi đọc số

- Luật nhận diện (ticket 04, 15) được chỉnh trên chữ Tesseract đọc ra, kể cả các kiểu lỗi OCR hay gặp của Tesseract. Số của Apple Vision vì vậy có thể thấp hơn khả năng thật của nó. Chưa tìm hiểu vì sao Vision đề xuất thừa nhiều hơn.
- Chỉ có 6 Tài liệu, 44 trang. Chênh lệch vài Lần nhắc nằm trong mức dao động.

## Đề xuất

**Giữ Tesseract làm engine mặc định trên macOS.** Độ phủ hai engine ngang nhau, nhưng Tesseract chính xác hơn (95,3% so với 92,5%) và phủ Địa chỉ tốt hơn: Địa chỉ đang là Loại yếu nhất, cần lên ≥95% ở ticket 16. Apple Vision là lựa chọn trong Cài đặt khi cần OCR nhanh.

Ý tưởng cho ticket 16 (chưa đo): mỗi engine sót những chỗ khác nhau, nên gộp Đề xuất từ chữ của cả hai engine có thể nâng độ phủ Người. Đổi lại sẽ mất thêm thời gian OCR, và số đề xuất thừa có thể tăng.
