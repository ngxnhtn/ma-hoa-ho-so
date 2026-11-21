# 15: Chỉnh luật nhận diện theo dữ liệu chuẩn

**What to build:** Sửa Đề xuất theo số đo đầu tiên trên dữ liệu chuẩn (ticket 04, mục Số đo) và các quyết định của người dùng ngày 2026-11-22:

1. Số văn bản (số bản án, thụ lý, quyết định, cáo trạng, biên bản, kết luận giám định) **được che**, Loại mới "Số văn bản". Thay cho dòng "không che số bản án/thụ lý/quyết định" của ticket 04; ngày xét xử vẫn không che.
2. Ngày sinh không tự Đề xuất nữa; Loại vẫn còn để đánh dấu tay. Nơi sinh "sinh năm …, tại …" vẫn là Địa chỉ.
3. Khu vực là mọi địa danh hành chính đứng riêng (xã, phường, thị trấn, huyện, quận, thị xã, thành phố thuộc tỉnh, khu vực), sau tên cơ quan (Tòa án, Viện kiểm sát, Công an, Ủy ban nhân dân, Thi hành án dân sự) hoặc trong thân bài. Nhãn theo cấp: "khu vực A", "xã A", "huyện A"…
4. Cấp tỉnh, thành phố trực thuộc trung ương đứng riêng không Đề xuất. Tên tỉnh đi kèm cấp dưới ("khu vực 10 - Hà Nội", "xã X, tỉnh Y") thuộc Lần nhắc đó.
5. Số khung, số máy, IMEI: Đề xuất Loại Khác, Tên loại theo chữ đứng trước ("Số khung #1").

Không cần quyết định, sửa luôn:

- Khu vực: mọi kiểu gạch nối OCR đọc ra ("—", "—-", "10—") không làm rơi tên tỉnh phía sau (đang làm lộ); "khu vực" bị OCR đọc sai một chữ.
- Người chỉ nhắc trong thân bài: "anh/chị/em/cháu/ông/bà X" (cả tên một chữ), "tên là “X”", "giám định viên X", "điều tra viên X".
- Địa chỉ trong thân bài không có dấu hiệu "trú tại": cụm bắt đầu bằng thôn, xóm, ấp, đường, ngõ…; "tại:", "địa chỉ tại", "ở tại".
- Biển số sau "biển kiểm soát số".

**Blocked by:** 04

**Status:** done

- [x] Mỗi mục trên có test ở `suggest()` hoặc Nhãn của Hồ sơ, bằng văn bản giả
- [x] `hoso eval pdfs` chạy lại, ghi số đo mới vào đây; chỗ còn sót có lý do
- [x] GLOSSARY, hướng dẫn dữ liệu chuẩn cập nhật theo các quyết định

## Số đo

`hoso eval pdfs`, 2026-11-22, cùng dữ liệu chuẩn với ticket 04 (dữ liệu chuẩn vẫn ghi số văn bản là Giấy tờ):

```
Loại         Chuẩn  Đã che  Độ phủ Đúng Loại  Đề xuất  Đúng  Chính xác
Người          565     189   33.5%       181      189   179      94.7%
Địa chỉ         63      49   77.8%        48       59    55      93.2%
Giấy tờ         39      38   97.4%         3        3     3     100.0%
Số văn bản       0       0       —         0       43    35      81.4%
Ngày sinh        1       0    0.0%         0        0     0          —
Liên lạc         8       7   87.5%         7       10    10     100.0%
Biển số         18      17   94.4%         8       10     9      90.0%
Tài khoản        0       0       —         0        1     1     100.0%
Khu vực         96      83   86.5%        80      115   108      93.9%
Khác            20       3   15.0%         2        9     9     100.0%
Tổng           810     386   47.7%       329      439   409      93.2%
```

Trước ticket này: độ phủ 25.9%, chính xác 80.1%.

Còn sót (`--missed`):

- 366 Lần nhắc Người thuộc Thực thể đã che ở chỗ khác (tên gọi nhắc lại): lan truyền, ticket 05. Không tính phần này, độ phủ là 386/444 = 87%.
- Dữ liệu chuẩn kiểu cũ của 20260605151250: Khác cho cả "Công an xã …", "Thi hành án dân sự …", cả cụm "số khung: …, số máy: …"; Tòa án/VKS phủ cả tên cơ quan. Cần người dùng đánh dấu lại.
- Người chỉ nêu tên sau chữ ký, chức danh ("chữ ký của … Nguyễn Văn A - giám định viên"; "công an xã X: Nguyễn Văn A").
- Một số chỗ OCR nhiễu ("khu vực 10- [Hà Nội").
- Đề xuất thừa: phần lớn là chỗ dữ liệu chuẩn chưa đánh dấu (một số "Bản án số", người có lẽ đã Giữ lại).

