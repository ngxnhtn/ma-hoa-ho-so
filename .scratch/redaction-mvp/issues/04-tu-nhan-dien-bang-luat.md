# 04: Tự nhận diện bằng luật cho phần lý lịch

**What to build:** Khi mở Tài liệu, app tự đề xuất Thực thể dựa vào cấu trúc cố định của bản án và cáo trạng: họ tên sau số thứ tự bị cáo/đương sự, "sinh năm/ngày" (Ngày sinh), "Nơi sinh/cư trú/ĐKHKTT:" (Địa chỉ, che toàn bộ cụm kể cả tỉnh/thành), "Bố đẻ/Mẹ đẻ/Vợ/Chồng/Con:", "Số giam:", "CCCD/CMND/hộ chiếu số" (Giấy tờ), "Thẩm phán/Hội thẩm/Thư ký/Kiểm sát viên: Ông/Bà …", điện thoại/email (Liên lạc), Biển số, Tài khoản, Tổ chức. Luật phải chịu được lỗi OCR phổ biến. **Mặc định mọi Thực thể đều bị che**; mỗi Thực thể có công tắc Giữ lại. Thực thể Giữ lại không chiếm số Nhãn. Không che: số bản án/thụ lý/quyết định, ngày xét xử, giới tính, dân tộc, quốc tịch, nghề nghiệp, trình độ văn hoá.

**Blocked by:** 02, 03

**Status:** in-progress (luật đã xong; chờ dữ liệu chuẩn của ticket 03 để đo)

- [ ] Đề xuất hiện trong danh sách Thực thể kèm Vùng che trên trang
- [ ] Bật Giữ lại thì Thực thể không bị che khi xuất và các Nhãn khác được đánh số lại cho liền
- [ ] `cli eval` báo độ phủ của Người và Địa chỉ trong phần lý lịch; ghi lại số đo vào ticket
- [ ] Không có trường nào trong danh sách "không che" bị đề xuất

## Số đo

Chưa có: chờ dữ liệu chuẩn (`pdfs/*.truth.json`, ticket 03). Khi có, chạy `hoso eval pdfs` và ghi bảng vào đây.

Số Đề xuất trên 6 Tài liệu mẫu (2026-11-22, chưa đối chiếu dữ liệu chuẩn): 11–48 Thực thể mỗi Tài liệu, chủ yếu là Người, Ngày sinh, Địa chỉ; có Liên lạc, Biển số, Tài khoản, Giấy tờ.

## Để lại sau review

- "Ba" không dấu trước tên (OCR mất dấu của "Bà"): chưa nhận, vì "Ba" cũng là tên người.
- Địa chỉ của chính Toà án/cơ quan ("Toà án…, địa chỉ: …") vẫn được Đề xuất: che thừa, người dùng Giữ lại.
- `eval` chấm cả Tài liệu, chưa tách riêng phần lý lịch.
- Hai người khác nhau trùng họ tên bị gộp thành một Thực thể: tách Thực thể thuộc ticket 05.
- Lần nhắc của Thực thể Giữ lại chưa bấm chọn được trên trang.
