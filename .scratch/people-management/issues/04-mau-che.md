# 04: Màu che từng Thực thể

**What to build:** Người dùng chọn màu tô cho từng Thực thể trong 5 preset (không color wheel): Người mặc định vàng chữ đen, mọi Nhãn che khác mặc định đen chữ trắng. Màu áp dụng nhất quán trên ô che ở trang xem, Tên nhãn trong cột, và ô che trong PDF Bản đã che xuất ra; chữ Tên nhãn trên nền ô luôn đọc được. Ô Chưa chắc vẫn nhận ra ngay (viền đứt hổ phách + "?"), không lẫn với ô vàng đặc.

**Blocked by:** 02 (Vai trò của Người).

**Status:** ready-for-agent

- [ ] Đổi màu trong màn chi tiết qua 5 preset: Đen, Vàng, Xanh dương, Đỏ son, Xanh lá; một lần đổi là một bước Hoàn tác
- [ ] Ô trên trang, Tên nhãn trong cột, và ô trong PDF xuất ra cùng một màu; chữ trên nền ô đủ tương phản đọc ở mọi preset (có kiểm tra tự động)
- [ ] Bộ 5 màu phân biệt được với người mù màu thường gặp; in trắng đen (hoặc xem bản xám) ô che vẫn che kín chữ
- [ ] Hồ sơ cũ mở lên: màu về đúng mặc định (Người vàng, còn lại đen), mọi công duyệt cũ nguyên vẹn
- [ ] Ô Chưa chắc và vệt con dấu nhìn vào vẫn phân biệt được với mọi preset màu
