# 06: Hồ sơ nhiều Tài liệu và Nhãn ghim

**What to build:** Công việc được lưu vào một file `.hoso` (SQLite, không mã hoá). File này chứa Tài liệu, kết quả OCR, Thực thể, Lần nhắc, Vùng che và trạng thái Duyệt. Mặc định mỗi Tài liệu là một Hồ sơ riêng; người dùng có thể thêm Tài liệu vào Hồ sơ đang có, và Nhãn được dùng chung trong cả Hồ sơ.

Nhãn ghim không bao giờ bị đánh số lại. Có hai loại Nhãn ghim: Nhãn người dùng sửa tay, và mọi Nhãn đã từng xuất. Thực thể mới nhận số tiếp sau số lớn nhất đã ghim.

Màn Duyệt có thêm sửa Nhãn hàng loạt và Undo/Redo. Nút "Xuất bảng đối chiếu" xuất một file CSV/XLSX cho cả Hồ sơ. Bảng đối chiếu không bao giờ được nhúng vào Bản đã che.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Đóng app rồi mở lại `.hoso` thì trạng thái giữ nguyên
- [ ] Test kịch bản: xuất bản án → thêm cáo trạng có người mới xuất hiện trước → Nhãn đã xuất không đổi, người mới nhận `#n+1`
- [ ] Sửa tay một Nhãn thì Nhãn đó được ghim
- [ ] Undo/Redo cho mọi thao tác Duyệt
- [ ] Bảng đối chiếu có Nhãn, Loại, giá trị gốc, trạng thái Giữ lại
- [ ] Tài liệu là một kiểu dữ liệu riêng trong engine, thay cho mảng byte PDF đang truyền qua `Engine` và trạng thái Tauri (để lại từ review ticket 01)
