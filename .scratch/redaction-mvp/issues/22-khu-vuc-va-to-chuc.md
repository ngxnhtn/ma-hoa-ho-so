# 22: Khu vực cho mọi cơ quan nhà nước, Tổ chức theo Nghị quyết 03

**What to build:** Hai thay đổi về luật nhận diện và cách đặt Tên nhãn.

**Khu vực** mở rộng sang mọi cơ quan nhà nước: địa danh có từ chỉ cấp đứng ngay sau tên Công an, Cơ quan điều tra, UBND… cũng là Khu vực, như Tòa án, VKS, Thi hành án hiện nay. Cùng một nơi thì dùng chung một Tên nhãn, dù đứng sau cơ quan nào: "Tòa án nhân dân huyện Gia Lâm", "Công an huyện Gia Lâm" và "Ủy ban nhân dân huyện Gia Lâm" đều thành `huyện A`. Như vậy người đọc vẫn biết các cơ quan đó cùng thẩm quyền.

**Tổ chức** chỉ còn tổ chức ngoài nhà nước. Tên nhãn làm theo Nghị quyết 03/2017/NQ-HĐTP: giữ loại hình, thay tên riêng bằng chữ cái đầu ("Công ty TNHH Bình Minh" → `Công ty TNHH B`).

**Blocked by:** 21

**Status:** todo

Khu vực:
- [ ] Đề xuất Khu vực sau Công an ("Công an xã Phú Minh"), Cơ quan điều tra ("Cơ quan CSĐT Công an huyện Gia Lâm", "Cơ quan An ninh điều tra…", cơ quan điều tra của VKS, Quân đội), Nhà tạm giữ, Trại tạm giam thuộc Công an, và Ủy ban nhân dân. Tòa án, VKS, Thi hành án vẫn như cũ
- [ ] Phải có từ chỉ cấp (xã, phường, thị trấn, huyện, quận, thị xã, thành phố, khu vực…) ngay sau tên cơ quan. "anh Công an xã" hay "Trường THCS Phú Minh" không phải Khu vực. Cấp tỉnh đứng riêng ("Công an tỉnh Bắc Ninh") vẫn không che
- [ ] Cơ quan nhà nước khác (Chi cục Thuế, Phòng…, Văn phòng đăng ký đất đai, trạm y tế, trường công lập có từ chỉ cấp): không tự nhận diện. Người dùng bôi đen địa danh, chọn Khu vực, và Thực thể đó gộp vào Khu vực cùng nơi đã có (cùng Tên nhãn)
- [ ] Cùng một nơi đứng sau bất kỳ cơ quan nào là một Thực thể. Các cách viết của cùng một nơi mà Khu vực đang nhận ra được thì vẫn nhận ra như cũ

Tổ chức:
- [ ] Đề xuất Tổ chức: Công ty, Doanh nghiệp tư nhân, Hợp tác xã, và thêm **Ngân hàng**. Lấy cả cụm, kể cả chi nhánh ("Ngân hàng TMCP Ngoại thương Việt Nam chi nhánh Gia Lâm" → `Ngân hàng TMCP N`)
- [ ] Tên nhãn = loại hình đúng như chữ trong văn bản ("Công ty TNHH", "Công ty cổ phần", "Hợp tác xã", "Ngân hàng TMCP"…) + chữ cái đầu của từ đầu tiên sau loại hình, viết hoa không dấu ("Công ty TNHH Xây dựng Hùng Vương" → `Công ty TNHH X`). Trùng chữ cái thì thêm số theo thứ tự xuất hiện (`Công ty TNHH B1`, `Công ty TNHH B2`). Tổ chức Giữ lại hoặc có Tên nhãn tuỳ chỉnh không chiếm chữ cái
- [ ] Tổ chức người dùng tạo tay: nhận loại hình từ đầu Giá trị gốc như trên. Không nhận ra loại hình thì dùng `Tổ chức #1` (mặc định tự chọn, chưa hỏi người dùng)
- [ ] Lớp chữ của Bản đã che đọc ra Tên nhãn. Kiểm tra Rò rỉ không báo nhầm `Công ty TNHH B` là gần giống "Công ty TNHH Bình Minh" (cùng kiểu ngoại lệ đã làm cho Che Tên gọi ở ticket 20, chỉ áp đúng vị trí chữ cái), có test
- [ ] Test ở engine; phần giao diện kiểm tra tay. Sau khi người dùng làm lại Dữ liệu chuẩn thì đo lại bằng `hoso eval`

## Comments

- 2026-12-10, quyết định khi đặt ticket (grill với người dùng):
  - Ban đầu người dùng muốn "chỉ cơ quan tư pháp" là Khu vực, còn cơ quan khác vào Tổ chức. Sau đó người dùng chọn cho cùng địa danh dùng chung chữ cái ("khi xem, người ta còn biết cùng khu vực, cùng thẩm quyền"). Vì vậy phần địa danh của mọi cơ quan nhà nước được xử lý như Khu vực, và Tổ chức chỉ còn tổ chức ngoài nhà nước.
  - Ngân hàng, doanh nghiệp nhà nước (Agribank…) là Tổ chức, vì là doanh nghiệp chứ không phải cơ quan. Chi nhánh của Tổ chức bị che chung với cả cụm, không dùng chữ cái của Khu vực, vì chi nhánh không nói gì về thẩm quyền.
  - Chữ cái của Tổ chức lấy theo tên thật (Nghị quyết 03, Điều 7: "Công ty TNHH Bình Minh" → "Công ty TNHH B"), giống cách Che Tên gọi làm cho Người. Không dùng dãy A, B, C theo thứ tự xuất hiện.
  - Khu vực vẫn đánh chữ cái theo cấp như cũ (`xã A`, `huyện A`).
