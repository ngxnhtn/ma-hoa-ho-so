# 24: Đề xuất che chỉ khi bấm, Che đồng loạt luôn chạy, công tắc Dữ liệu chuẩn

**What to build:** Mở Tài liệu thì app chỉ OCR, không còn tự Đề xuất. Người dùng bấm nút **Đề xuất che**, chọn Nhãn che trong popup, rồi app mới nhận diện và che. Bỏ hẳn "Tự đề xuất khi mở", và bỏ việc chọn Nhãn che tự nhận diện trong Cài đặt.

Trước đây chưa nhận Đề xuất thì Thực thể tạo tay không được Lan truyền, và "Tự đề xuất khi mở" kiêm luôn việc bật chế độ đánh dấu Dữ liệu chuẩn. Từ ticket này, Lan truyền đổi tên thành **Che đồng loạt** và luôn chạy. Đánh dấu Dữ liệu chuẩn có công tắc riêng.

**Blocked by:** 23

**Status:** in-progress

Mở Tài liệu:
- [x] Bỏ "Tự đề xuất khi mở" trong Cài đặt và công tắc ở màn hình chào. Mở Tài liệu chỉ OCR: không Đề xuất, không tìm con dấu. Giá trị cũ đã lưu (`tu-de-xuat-khi-mo`) bỏ qua
- [x] Bỏ mục "Tự nhận diện các Nhãn che" khỏi Cài đặt
- [x] Màn hình chào, bước 2: "Bấm Đề xuất che rồi soát lại; bôi đen chữ hoặc tìm để che thêm". Thông báo OCR xong cũng nhắc bấm Đề xuất che, không còn "đang Đề xuất và Lan truyền…"

Nút Đề xuất che (trước là "Đề xuất"):
- [x] Chỉ bấm được khi OCR đã xong, dù xong hay thất bại. OCR đang chạy hoặc đang chờ thì nút mờ: "Chờ OCR xong"
- [x] Bấm thì hiện popup "Đề xuất che":
  - ô tick cho Tên người, Địa chỉ, Số văn bản, Giấy tờ, Khu vực, Tổ chức, cộng ô Con dấu, chữ ký (không có Khác)
  - nút "Bắt đầu che", mờ khi chưa tick ô nào, và nút "Huỷ". Esc hoặc bấm ra ngoài popup là Huỷ
  - bàn phím đi vòng trong popup như hộp Cài đặt
- [x] Popup tick sẵn lựa chọn lần trước, dùng chung cho mọi Tài liệu. Lần đầu tick sẵn Tên người, Khu vực, Con dấu, chữ ký. Lựa chọn đã lưu trong Cài đặt từ trước vẫn dùng được (kể cả cách đổi Nhãn che cũ sang Giấy tờ)
- [x] OCR thất bại: nút vẫn hiện, popup chỉ cho tick Con dấu, chữ ký. Các Nhãn che khác bị mờ, ghi "cần OCR"
- [x] Bấm "Bắt đầu che" thì chạy như nút Đề xuất cũ, cho Tài liệu đang xem: Thực thể đã có giữ nguyên, chỗ đã xoá không đặt lại. Thanh trạng thái báo số Thực thể và con dấu đã thêm

Che đồng loạt (thay tên Lan truyền):
- [x] Thực thể người dùng tạo luôn được Che đồng loạt, kể cả khi chưa bấm Đề xuất che. Ngoại lệ là khi đang đánh dấu Dữ liệu chuẩn
- [x] Đổi chữ "Lan truyền" thành "Che đồng loạt" trong giao diện, chú thích code, hướng dẫn và tài liệu nghiên cứu. Tên trong code (`propagate`) giữ nguyên

Đánh dấu Dữ liệu chuẩn:
- [x] Menu ⋯ Dữ liệu chuẩn có mục "Đánh dấu Dữ liệu chuẩn" có dấu tick. Áp riêng từng Tài liệu, mặc định tắt
- [x] Khi bật: không Che đồng loạt, nút Đề xuất che mờ, di chuột vào thì ghi "Đang đánh dấu Dữ liệu chuẩn: không Đề xuất, không Che đồng loạt". Thanh công cụ có nhãn nhỏ "Dữ liệu chuẩn" ở chỗ nút Đề xuất che
- [x] Chỉ bật được khi Hồ sơ chưa có Thực thể nào (Vùng che vẽ tay chưa gắn Thực thể không tính). Đã có Thực thể thì mục bị mờ, ghi "Hoàn tác hoặc xoá hết Thực thể trước". Tắt thì lúc nào cũng được
- [x] "Mở Dữ liệu chuẩn để sửa" tự bật mục này cho Tài liệu đó
- [x] "Lưu Dữ liệu chuẩn…" mà mục này đang tắt thì hỏi lại: "Tài liệu này không đánh dấu ở chế độ Dữ liệu chuẩn (có thể đã Đề xuất hoặc Che đồng loạt). Vẫn lưu?" Câu hỏi này đi cùng câu hỏi hiện có về Vùng che vẽ tay chưa gắn
- [x] Bật hay tắt mục này không tính là một bước Hoàn tác

Tài liệu và kiểm tra:
- [x] Viết lại `docs/huong-dan-du-lieu-chuan.md`: bật "Đánh dấu Dữ liệu chuẩn" trong menu ⋯ trước khi tạo Thực thể, thay cho bước tắt "Tự đề xuất khi mở"
- [x] Test ở engine cho Che đồng loạt luôn chạy và không chạy khi đánh dấu Dữ liệu chuẩn
- [ ] Phần giao diện kiểm tra tay

## Comments

- 2026-12-10, quyết định khi đặt ticket (grill với người dùng):
  - Người dùng muốn mặc định không tự Đề xuất: phải bấm nút mới nhận diện, và chọn Nhãn che ngay lúc bấm.
  - Không cho bấm trước khi OCR xong (người dùng chọn chờ OCR, không đặt lịch chạy sau OCR). Mở nhiều tab thì quay lại từng tab bấm Đề xuất che. Không có nút Đề xuất che cho mọi tab.
  - Che đồng loạt luôn chạy (người dùng chọn), chứ không chỉ chạy sau Đề xuất như trước. Vì vậy đánh dấu Dữ liệu chuẩn cần công tắc riêng. Nếu không có công tắc thì Dữ liệu chuẩn dựng từ chính Che đồng loạt, và `hoso eval` đo nó sẽ ra đẹp hơn thực tế.
  - Đổi "Lan truyền" thành "Che đồng loạt" vì người dùng thấy "Lan truyền" nghe sượng, không thân thiện.
  - Công tắc chỉ bật được khi Hồ sơ chưa có Thực thể nào, để Dữ liệu chuẩn không lẫn các Lần nhắc đã tự gắn từ trước.
- 2026-12-10, trước khi làm: test ở ba chỗ (người dùng chọn): `Case` (Che đồng loạt luôn chạy, không chạy khi đánh dấu Dữ liệu chuẩn, mở Dữ liệu chuẩn thì tự bật), `Review` (công tắc chỉ bật khi chưa có Thực thể, không thành bước Hoàn tác), `Review` (Đề xuất con dấu khi chưa có Hồ sơ, tức OCR thất bại).
- Cách làm:
  - Cờ "đang đánh dấu Dữ liệu chuẩn" nằm trong Hồ sơ (`Case::marking_ground_truth`), thay cho cờ cũ "đã nhận Đề xuất". Thực thể mới được Che đồng loạt trừ khi cờ bật (`propagate_after_new_entity`). `Case::from_ground_truth` bật cờ. `suggest_and_propagate` báo lỗi khi cờ bật, nên lệnh Đề xuất che (cả con dấu) bị từ chối ở engine chứ không chỉ ở giao diện.
  - Bật, tắt qua `Review::set_marking_ground_truth`: đặt cờ cho cả các trạng thái trong lịch sử Hoàn tác, nên Hoàn tác, Làm lại không đổi chế độ.
  - Mở Tài liệu không còn Đề xuất (bỏ `suggest`, `seals` của tab và `Review::start_seals`). Lệnh `suggest` chạy được khi OCR thất bại, chỉ với con dấu.
  - Giao diện: popup `SuggestDialog` dùng chung khung `Dialog` với hộp Cài đặt (lớp phủ, Esc, giữ con trỏ trong hộp). Lựa chọn lưu ở các khoá cũ (`loai-tu-nhan-dien`, `tu-che-con-dau`), chỉ lưu khi bấm "Bắt đầu che".
- Sửa theo review:
  - Xoá hết Thực thể, bật chế độ rồi Hoàn tác thì Thực thể từ Đề xuất, Che đồng loạt quay lại mà chế độ vẫn bật, và lưu Dữ liệu chuẩn không bị hỏi lại. Giờ khi bật, trạng thái có Thực thể từ trước giữ nguyên cờ tắt: Hoàn tác về đó là ra khỏi chế độ (nhãn "Dữ liệu chuẩn" mất).
  - Luật "không Đề xuất khi đánh dấu" chuyển vào engine; thêm test bật chế độ qua `Review` rồi tạo Thực thể thì không Che đồng loạt.
  - Mục menu khi OCR chưa xong ghi "Chờ OCR xong"; dùng chung một câu chú thích chế độ; tài liệu nghiên cứu còn "Loại thực thể".
- Cố ý để như vậy:
  - Hoàn tác "Mở Dữ liệu chuẩn để sửa" là về Hồ sơ trước khi mở, kể cả chế độ (trước đó tắt thì tắt lại). Mở file là một bước Hoàn tác như trước; chỉ bấm công tắc mới không tính.
  - Popup có thêm nút ✕ ở góc như hộp Cài đặt (đóng như Huỷ). Thông báo OCR thất bại nhắc Đề xuất che con dấu vẫn dùng được.
