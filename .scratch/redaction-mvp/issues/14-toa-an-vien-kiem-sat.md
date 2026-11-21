# 14: Che Tòa án và Viện kiểm sát

**What to build:** Thêm hai Loại thực thể **Tòa án** và **Viện kiểm sát**, che cả cụm tên, Nhãn đánh chữ cái theo thứ tự xuất hiện:
- cấp khu vực: "Tòa án khu vực A", "VKS khu vực A";
- cấp tỉnh: "Tòa án tỉnh A", "VKS tỉnh A".

Tự Đề xuất mọi chỗ xuất hiện "Tòa án nhân dân / TAND / Viện kiểm sát nhân dân / VKSND" kèm địa danh (khu vực N - Tỉnh, tỉnh/thành phố X), kể cả viết hoa toàn bộ, ngắt dòng, và lỗi OCR về dấu. Các cách viết khác nhau của cùng một cơ quan gộp thành một Thực thể. Công an và Trại tạm giam để sau.

**Blocked by:** 04, 13

**Status:** done (chờ kiểm tra tay)

- [ ] "Tòa án nhân dân khu vực 10 - Hà Nội" (mọi cách viết) → một Thực thể, Nhãn "Tòa án khu vực A"
- [ ] VKS tương tự; cấp tỉnh có Nhãn riêng
- [ ] Test: luật nhận diện, gộp các cách viết, đánh chữ cái
