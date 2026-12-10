# 24: Đề xuất che chỉ khi bấm, Che đồng loạt luôn chạy, công tắc Dữ liệu chuẩn

**What to build:** Mở Tài liệu thì app chỉ OCR, không còn tự Đề xuất. Người dùng bấm nút **Đề xuất che**, chọn Nhãn che trong popup, rồi app mới nhận diện và che. Bỏ hẳn "Tự đề xuất khi mở", và bỏ việc chọn Nhãn che tự nhận diện trong Cài đặt.

Trước đây chưa nhận Đề xuất thì Thực thể tạo tay không được Lan truyền, và "Tự đề xuất khi mở" kiêm luôn việc bật chế độ đánh dấu Dữ liệu chuẩn. Từ ticket này, Lan truyền đổi tên thành **Che đồng loạt** và luôn chạy. Đánh dấu Dữ liệu chuẩn có công tắc riêng.

**Blocked by:** 23

**Status:** open

Mở Tài liệu:
- [ ] Bỏ "Tự đề xuất khi mở" trong Cài đặt và công tắc ở màn hình chào. Mở Tài liệu chỉ OCR: không Đề xuất, không tìm con dấu. Giá trị cũ đã lưu (`tu-de-xuat-khi-mo`) bỏ qua
- [ ] Bỏ mục "Tự nhận diện các Nhãn che" khỏi Cài đặt
- [ ] Màn hình chào, bước 2: "Bấm Đề xuất che rồi soát lại; bôi đen chữ hoặc tìm để che thêm". Thông báo OCR xong cũng nhắc bấm Đề xuất che, không còn "đang Đề xuất và Lan truyền…"

Nút Đề xuất che (trước là "Đề xuất"):
- [ ] Chỉ bấm được khi OCR đã xong, dù xong hay thất bại. OCR đang chạy hoặc đang chờ thì nút mờ: "Chờ OCR xong"
- [ ] Bấm thì hiện popup "Đề xuất che":
  - ô tick cho Tên người, Địa chỉ, Số văn bản, Giấy tờ, Khu vực, Tổ chức, cộng ô Con dấu, chữ ký (không có Khác)
  - nút "Bắt đầu che", mờ khi chưa tick ô nào, và nút "Huỷ". Esc hoặc bấm ra ngoài popup là Huỷ
  - bàn phím đi vòng trong popup như hộp Cài đặt
- [ ] Popup tick sẵn lựa chọn lần trước, dùng chung cho mọi Tài liệu. Lần đầu tick sẵn Tên người, Khu vực, Con dấu, chữ ký. Lựa chọn đã lưu trong Cài đặt từ trước vẫn dùng được (kể cả cách đổi Nhãn che cũ sang Giấy tờ)
- [ ] OCR thất bại: nút vẫn hiện, popup chỉ cho tick Con dấu, chữ ký. Các Nhãn che khác bị mờ, ghi "cần OCR"
- [ ] Bấm "Bắt đầu che" thì chạy như nút Đề xuất cũ, cho Tài liệu đang xem: Thực thể đã có giữ nguyên, chỗ đã xoá không đặt lại. Thanh trạng thái báo số Thực thể và con dấu đã thêm

Che đồng loạt (thay tên Lan truyền):
- [ ] Thực thể người dùng tạo luôn được Che đồng loạt, kể cả khi chưa bấm Đề xuất che. Ngoại lệ là khi đang đánh dấu Dữ liệu chuẩn
- [ ] Đổi chữ "Lan truyền" thành "Che đồng loạt" trong giao diện, chú thích code, hướng dẫn và tài liệu nghiên cứu. Tên trong code (`propagate`) giữ nguyên

Đánh dấu Dữ liệu chuẩn:
- [ ] Menu ⋯ Dữ liệu chuẩn có mục "Đánh dấu Dữ liệu chuẩn" có dấu tick. Áp riêng từng Tài liệu, mặc định tắt
- [ ] Khi bật: không Che đồng loạt, nút Đề xuất che mờ, di chuột vào thì ghi "Đang đánh dấu Dữ liệu chuẩn: không Đề xuất, không Che đồng loạt". Thanh công cụ có nhãn nhỏ "Dữ liệu chuẩn" ở chỗ nút Đề xuất che
- [ ] Chỉ bật được khi Hồ sơ chưa có Thực thể nào (Vùng che vẽ tay chưa gắn Thực thể không tính). Đã có Thực thể thì mục bị mờ, ghi "Hoàn tác hoặc xoá hết Thực thể trước". Tắt thì lúc nào cũng được
- [ ] "Mở Dữ liệu chuẩn để sửa" tự bật mục này cho Tài liệu đó
- [ ] "Lưu Dữ liệu chuẩn…" mà mục này đang tắt thì hỏi lại: "Tài liệu này không đánh dấu ở chế độ Dữ liệu chuẩn (có thể đã Đề xuất hoặc Che đồng loạt). Vẫn lưu?" Câu hỏi này đi cùng câu hỏi hiện có về Vùng che vẽ tay chưa gắn
- [ ] Bật hay tắt mục này không tính là một bước Hoàn tác

Tài liệu và kiểm tra:
- [ ] Viết lại `docs/huong-dan-du-lieu-chuan.md`: bật "Đánh dấu Dữ liệu chuẩn" trong menu ⋯ trước khi tạo Thực thể, thay cho bước tắt "Tự đề xuất khi mở"
- [ ] Test ở engine cho Che đồng loạt luôn chạy và không chạy khi đánh dấu Dữ liệu chuẩn
- [ ] Phần giao diện kiểm tra tay

## Comments

- 2026-12-10, quyết định khi đặt ticket (grill với người dùng):
  - Người dùng muốn mặc định không tự Đề xuất: phải bấm nút mới nhận diện, và chọn Nhãn che ngay lúc bấm.
  - Không cho bấm trước khi OCR xong (người dùng chọn chờ OCR, không đặt lịch chạy sau OCR). Mở nhiều tab thì quay lại từng tab bấm Đề xuất che. Không có nút Đề xuất che cho mọi tab.
  - Che đồng loạt luôn chạy (người dùng chọn), chứ không chỉ chạy sau Đề xuất như trước. Vì vậy đánh dấu Dữ liệu chuẩn cần công tắc riêng. Nếu không có công tắc thì Dữ liệu chuẩn dựng từ chính Che đồng loạt, và `hoso eval` đo nó sẽ ra đẹp hơn thực tế.
  - Đổi "Lan truyền" thành "Che đồng loạt" vì người dùng thấy "Lan truyền" nghe sượng, không thân thiện.
  - Công tắc chỉ bật được khi Hồ sơ chưa có Thực thể nào, để Dữ liệu chuẩn không lẫn các Lần nhắc đã tự gắn từ trước.
