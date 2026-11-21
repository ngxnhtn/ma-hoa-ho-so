# 04: Tự nhận diện bằng luật cho phần lý lịch

**What to build:** Khi mở Tài liệu, app tự đề xuất Thực thể dựa vào cấu trúc cố định của bản án và cáo trạng: họ tên sau số thứ tự bị cáo/đương sự, "sinh năm/ngày" (Ngày sinh), "Nơi sinh/cư trú/ĐKHKTT:" (Địa chỉ, che toàn bộ cụm kể cả tỉnh/thành), "Bố đẻ/Mẹ đẻ/Vợ/Chồng/Con:", "Số giam:", "CCCD/CMND/hộ chiếu số" (Giấy tờ), "Thẩm phán/Hội thẩm/Thư ký/Kiểm sát viên: Ông/Bà …", điện thoại/email (Liên lạc), Biển số, Tài khoản, Tổ chức. Luật phải chịu được lỗi OCR phổ biến. **Mặc định mọi Thực thể đều bị che**; mỗi Thực thể có công tắc Giữ lại. Thực thể Giữ lại không chiếm số Nhãn. Không che: số bản án/thụ lý/quyết định, ngày xét xử, giới tính, dân tộc, quốc tịch, nghề nghiệp, trình độ văn hoá.

**Blocked by:** 02, 03

**Status:** ready-for-agent

- [ ] Đề xuất hiện trong danh sách Thực thể kèm Vùng che trên trang
- [ ] Bật Giữ lại thì Thực thể không bị che khi xuất và các Nhãn khác được đánh số lại cho liền
- [ ] `cli eval` báo độ phủ của Người và Địa chỉ trong phần lý lịch; ghi lại số đo vào ticket
- [ ] Không có trường nào trong danh sách "không che" bị đề xuất
