# 05: Lan truyền và gom Thực thể

**What to build:** Từ các Thực thể đã biết (do luật đề xuất hoặc người dùng thêm), app tự tìm mọi Lần nhắc khác trong Tài liệu, so khớp mờ để chịu lỗi OCR. Quy tắc gom:
- Họ tên đầy đủ giống nhau sau chuẩn hoá thì là một Thực thể.
- Tên gọi ngắn ("bị cáo T") chỉ gán khi Hồ sơ có đúng **một** người mang tên gọi đó.
- Trường hợp mơ hồ thì gắn cờ Cần duyệt.

Người dùng gộp hoặc tách Thực thể trong màn Duyệt. Bấm vào một Thực thể thì mọi Lần nhắc của nó được tô sáng và có nút nhảy tới từng Lần nhắc.

**Blocked by:** 04

**Status:** done (chờ kiểm tra tay rồi merge)

- [x] Có test cho từng tình huống: tên đầy đủ bị OCR sai dấu, tên gọi ngắn duy nhất, hai người trùng tên gọi (phải gắn Cần duyệt), cha mẹ trùng họ với bị cáo (không được gộp)
- [x] Gộp/tách cập nhật Nhãn và Vùng che ngay
- [x] Lần nhắc Cần duyệt được xếp lên đầu trong màn Duyệt
- [ ] ~~`cli eval` đạt độ phủ ≥ 95% với Người và Địa chỉ trên 6 file mẫu (300dpi)~~: người dùng chấp nhận số đo dưới đây, mục tiêu chuyển sang ticket 16

## Số đo

`hoso eval pdfs` (Đề xuất rồi Lan truyền, như khi mở trong app), 2026-11-22:

```
Loại         Chuẩn  Đã che  Độ phủ Đúng Loại  Đề xuất  Đúng  Chính xác
Người          565     515   91.2%       507      538   521      96.8%
Địa chỉ         63      49   77.8%        48       59    55      93.2%
Giấy tờ         39      38   97.4%         3        3     3     100.0%
Số văn bản       0       0       —         0       43    35      81.4%
Ngày sinh        1       0    0.0%         0        0     0          —
Liên lạc         8       7   87.5%         7       10    10     100.0%
Biển số         18      17   94.4%         8       10     9      90.0%
Tài khoản        0       0       —         0        1     1     100.0%
Khu vực         96      87   90.6%        84      120   113      94.2%
Khác            20       3   15.0%         2       11    11     100.0%
Tổng           810     716   88.4%       659      795   758      95.3%
```

Trước ticket này: Người 33.8% / 94.8%, tổng 48.4% / 93.3%.

Chưa đạt 95% với Người (91.2%) và Địa chỉ (77.8%):

- Người: 40 Lần nhắc thuộc Thực thể đã che ở chỗ khác nhưng chưa tìm ra, phần lớn là họ tên hai, ba chữ trong thân bài mà OCR đọc lệch quá ngưỡng chịu lỗi, hoặc dạng "Văn Hùng" (phần cuối nhiều chữ); 10 Lần nhắc của người chỉ nêu tên sau chữ ký, chức danh.
- Địa chỉ: chưa đổi so với ticket 15; chỗ sót là địa chỉ trong thân bài ngắt nhiều dòng hoặc không có chữ chỉ cấp ("tại quán X, số 5 …"). Lan truyền không giúp vì địa chỉ hiếm khi lặp nguyên văn.
- Không lan truyền Địa chỉ dưới ba chữ, giá trị dưới bốn ký tự, và chỗ khớp viết hoa khác giá trị: thử lan truyền hết thì chính xác Người tụt còn 64% ("điện" khớp "Hiện"), Địa chỉ còn 76% ("Hà Nội" ở khắp nơi).

## Comments

- 2026-11-22, quyết định của người dùng:
  1. Tên gọi trùng giữa nhiều người: gán cho người được nhắc gần nhất phía trước (chưa ai thì gần nhất phía sau), gắn Cần duyệt.
  2. Lan truyền tự động sau Đề xuất khi mở, và mỗi khi người dùng tạo Thực thể mới.
  3. Tên gọi = chữ cuối của họ tên, viết hoa, đứng riêng; không tính khi liền với chữ viết hoa khác ("Việt Nam"), là giá trị của trường khác ("Giới tính: Nam"), mở đầu từ ghép quen thuộc ("Thành phố"), hoặc đã thuộc Thực thể khác.
  4. Lan truyền theo nguyên giá trị: mọi Loại trừ Ngày sinh; Tên gọi chỉ với Người.
  5. Họ tên OCR sai dấu: tìm chịu lỗi; chỗ khớp đúng chữ một Thực thể thì thuộc Thực thể đó; khớp mờ nhiều Thực thể thì Cần duyệt.
  6. Duyệt: gộp vào Thực thể cùng Loại, tách Lần nhắc đã chọn, đổi Loại thực thể, xác nhận Lần nhắc Cần duyệt; Thực thể mở ra được tô sáng trên trang.
- 2026-11-22, review hai hướng. Đã sửa:
  - tạo thêm người trùng Tên gọi thì các Tên gọi đã gán được gắn lại Cần duyệt (trừ chỗ người dùng đã xác nhận hoặc tách);
  - kết quả tìm kiếm bị bỏ chọn không bị Lan truyền gắn lại;
  - gộp không xoá cờ Cần duyệt, chỉ xác nhận hoặc tách mới xoá;
  - Đề xuất Tên gọi đã Giữ lại hoặc có Nhãn tuỳ chỉnh không bị nhập vào người khác;
  - Thực thể Giữ lại cũng tô sáng, bấm chọn được trên trang;
  - "miền Nam", "phía Bắc" không phải Tên gọi.

  Dọn code: `Case::suggest_and_propagate` dùng chung cho app và `hoso eval`; tên "spread" đổi theo GLOSSARY; `lone_capitalized_words` trả Lần nhắc; các lệnh Tauri sửa Hồ sơ dùng chung một hàm.
- 2026-11-22, quyết định của người dùng khi đóng ticket:
  - Chấp nhận độ phủ hiện tại (Người 91,2%, Địa chỉ 77,8%); mục tiêu 95% chuyển sang ticket 16.
  - Hồ sơ chưa nhận Đề xuất (mở mà bỏ "Tự đề xuất khi mở", như khi đánh dấu dữ liệu chuẩn) thì tạo Thực thể mới không Lan truyền, để dữ liệu chuẩn hoàn toàn do người đánh dấu. Bấm Đề xuất thì Lan truyền bật lại.
- Thêm theo yêu cầu khi kiểm tra tay:
  - nút Đề xuất cho Tài liệu mở mà không Tự đề xuất (giữ Thực thể đã đánh dấu, không thêm lại chỗ người dùng đã bỏ);
  - thanh báo OCR trên trang (tiến độ, thời gian còn lại, việc gì phải chờ);
  - ✎ sửa Loại, Tên loại và Nhãn tuỳ chỉnh cùng lúc (Nhãn trùng thì không đổi gì); ô đổi Loại trong danh sách Lần nhắc bỏ đi.
