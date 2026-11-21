# 14: Che khu vực của Tòa án và Viện kiểm sát

**What to build:** Thêm hai Loại thực thể **Tòa án** và **Viện kiểm sát**, che cả cụm tên, Nhãn đánh chữ cái theo thứ tự xuất hiện:
- cấp khu vực: "Tòa án khu vực A", "VKS khu vực A";
- cấp tỉnh: "Tòa án tỉnh A", "VKS tỉnh A".

Tự Đề xuất mọi chỗ xuất hiện "Tòa án nhân dân / TAND / Viện kiểm sát nhân dân / VKSND" kèm địa danh (khu vực N - Tỉnh, tỉnh/thành phố X), kể cả viết hoa toàn bộ, ngắt dòng, và lỗi OCR về dấu. Các cách viết khác nhau của cùng một cơ quan gộp thành một Thực thể. Công an và Trại tạm giam để sau.

**Blocked by:** 04, 13

**Status:** done (chờ kiểm tra tay)

- [ ] "Tòa án nhân dân khu vực 10 - Hà Nội" (mọi cách viết) → một Thực thể, Nhãn "Tòa án khu vực A"
- [ ] VKS tương tự; cấp tỉnh có Nhãn riêng
- [ ] Test: luật nhận diện, gộp các cách viết, đánh chữ cái

## Để lại sau review

- OCR đọc sai số khu vực ở dòng tiêu đề (ví dụ một chữ số) tạo thành Thực thể riêng ("Tòa án khu vực B"). Không tự gộp các số gần giống nhau vì có thể là hai Tòa khác nhau thật; người dùng xoá Thực thể đó rồi bôi đen tiêu đề và "Thêm vào" Thực thể đúng (gộp Thực thể thuộc ticket 05).
- Tòa cấp huyện/quận/thị xã (cách gọi cũ) được đánh Nhãn cấp khu vực.
- Một chữ viết hoa đứng ngay sau địa danh (ví dụ "Hà Nội Quyết định") có thể bị che theo; khoá gộp và cấp vẫn đúng.

## Thay đổi theo yêu cầu người dùng (sau khi làm)

Không che cả tên cơ quan nữa: **chỉ che phần địa danh**, Nhãn là "khu vực A" / "tỉnh A" ("Tòa án nhân dân [khu vực A]", "Viện kiểm sát nhân dân [khu vực A]"). Tòa án và Viện kiểm sát cùng khu vực dùng chung một Thực thể. Hai Loại Tòa án, Viện kiểm sát gộp thành Loại **Khu vực**; dữ liệu chuẩn cũ vẫn mở được.
