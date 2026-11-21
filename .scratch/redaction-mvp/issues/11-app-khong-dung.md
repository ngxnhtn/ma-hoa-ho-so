# 11: App không đứng khi chuyển trang và khi xuất

**What to build:** Chuyển trang mượt và xuất Bản đã che không làm đứng app. Các lệnh dựng trang, xuất, mở Tài liệu chạy nền thay vì trên luồng chính của cửa sổ. Ảnh trang đã xem được giữ lại, trang kế tiếp và trang trước được dựng sẵn. Ảnh hiển thị dùng JPEG thay PNG. Bản dev bật tối ưu cho các thư viện. Khi xuất có thanh tiến độ theo trang, trong lúc chờ vẫn xem và lật trang được.

**Blocked by:** 01, 02

**Status:** done (chờ kiểm tra tay)

- [ ] Lật trang không khựng, kể cả khi OCR đang chạy
- [ ] Xuất Bản đã che hiện tiến độ "Đang xuất trang n/N", cửa sổ không bị đứng
- [ ] Test: xuất báo tiến độ sau mỗi trang
