# 04: Tự nhận diện bằng luật cho phần lý lịch

**What to build:** Khi mở Tài liệu, app tự đề xuất Thực thể dựa vào cấu trúc cố định của bản án và cáo trạng: họ tên sau số thứ tự bị cáo/đương sự, "sinh năm/ngày" (Ngày sinh), "Nơi sinh/cư trú/ĐKHKTT:" (Địa chỉ, che toàn bộ cụm kể cả tỉnh/thành), "Bố đẻ/Mẹ đẻ/Vợ/Chồng/Con:", "Số giam:", "CCCD/CMND/hộ chiếu số" (Giấy tờ), "Thẩm phán/Hội thẩm/Thư ký/Kiểm sát viên: Ông/Bà …", điện thoại/email (Liên lạc), Biển số, Tài khoản, Tổ chức. Luật phải chịu được lỗi OCR phổ biến. **Mặc định mọi Thực thể đều bị che**; mỗi Thực thể có công tắc Giữ lại. Thực thể Giữ lại không chiếm số Nhãn. Không che: số bản án/thụ lý/quyết định, ngày xét xử, giới tính, dân tộc, quốc tịch, nghề nghiệp, trình độ văn hoá.

**Blocked by:** 02, 03

**Status:** done

- [x] Đề xuất hiện trong danh sách Thực thể kèm Vùng che trên trang
- [x] Bật Giữ lại thì Thực thể không bị che khi xuất và các Nhãn khác được đánh số lại cho liền
- [x] `cli eval` báo độ phủ của Người và Địa chỉ trong phần lý lịch; ghi lại số đo vào ticket
- [x] Không có trường nào trong danh sách "không che" bị đề xuất

## Số đo

`hoso eval pdfs`, 2026-11-22, 6 Tài liệu, chấm cả Tài liệu (chưa lan truyền, ticket 05):

```
Loại         Chuẩn  Đã che  Độ phủ Đúng Loại  Đề xuất  Đúng  Chính xác
Người          565     120   21.2%       112      114   110      96.5%
Địa chỉ         63      37   58.7%        37       37    35      94.6%
Giấy tờ         39       3    7.7%         3        3     3     100.0%
Ngày sinh        1       0    0.0%         0       43     1       2.3%
Liên lạc         8       7   87.5%         7       10    10     100.0%
Biển số         18       9   50.0%         6        8     7      87.5%
Tài khoản        0       0       —         0        1     1     100.0%
Khu vực         96      33   34.4%        33       61    55      90.2%
Khác            20       1    5.0%         0        0     0          —
Tổng           810     210   25.9%       198      277   222      80.1%
```

Nguyên nhân (`hoso eval pdfs --missed`, ngữ cảnh đã che chữ):

- Người: 386/445 Lần nhắc bị sót thuộc Thực thể đã che ở chỗ khác, phần lớn là tên gọi một chữ → lan truyền (ticket 05). 59 còn lại là người chỉ nhắc trong thân bài: "anh X", "cháu X", "giám định viên X", "tên là “X”".
- Giấy tờ: 36/36 chỗ sót là số văn bản (bản án, thụ lý, quyết định, cáo trạng, biên bản, kết luận giám định); dữ liệu chuẩn che chúng, trái với danh sách "không che" ở trên.
- Ngày sinh: dữ liệu chuẩn gần như không che (1/43 đúng).
- Khu vực: OCR đọc gạch nối thành "—", "—-", "10—" nên luật dừng ở "khu vực 10", để lộ tên thành phố phía sau; OCR đọc sai chữ "khu"; thiếu "Thi hành án dân sự"; dữ liệu chuẩn che cả xã/huyện/thị xã đứng riêng (sau "Công an", "UBND", trong thân bài) và không che cấp tỉnh/thành phố đứng riêng (0 Lần nhắc).
- Địa chỉ: cụm "thôn …, xã …" trong thân bài không có dấu hiệu "trú tại"; địa chỉ xuống dòng.
- Biển số: biển số xuống dòng; số khung, số máy (dữ liệu chuẩn ghi Biển số hoặc Khác).
- Dữ liệu chuẩn của 20260605151250 còn Tòa án/VKS kiểu cũ (phủ cả tên cơ quan) và Khác cho Công an, Thi hành án: cần đánh dấu lại.

## Để lại sau review

- "Ba" không dấu trước tên (OCR mất dấu của "Bà"): chưa nhận, vì "Ba" cũng là tên người.
- Địa chỉ của chính Toà án/cơ quan ("Toà án…, địa chỉ: …") vẫn được Đề xuất: che thừa, người dùng Giữ lại.
- `eval` chấm cả Tài liệu, chưa tách riêng phần lý lịch.
- Hai người khác nhau trùng họ tên bị gộp thành một Thực thể: tách Thực thể thuộc ticket 05.
- Lần nhắc của Thực thể Giữ lại chưa bấm chọn được trên trang.

## Comments

- 2026-11-22: theo dữ liệu chuẩn, người dùng quyết định che số văn bản (bản án, thụ lý, quyết định…) và không tự Đề xuất Ngày sinh; danh sách "không che" ở trên đổi theo ticket 15.
