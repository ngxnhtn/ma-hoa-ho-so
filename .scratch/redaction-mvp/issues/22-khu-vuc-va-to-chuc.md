# 22: Khu vực cho mọi cơ quan nhà nước, Tổ chức theo Nghị quyết 03

**What to build:** Hai thay đổi về luật nhận diện và cách đặt Tên nhãn.

**Khu vực** mở rộng sang mọi cơ quan nhà nước: địa danh có từ chỉ cấp đứng ngay sau tên Công an, Cơ quan điều tra, UBND… cũng là Khu vực, như Tòa án, VKS, Thi hành án hiện nay. Cùng một nơi thì dùng chung một Tên nhãn, dù đứng sau cơ quan nào: "Tòa án nhân dân huyện Gia Lâm", "Công an huyện Gia Lâm" và "Ủy ban nhân dân huyện Gia Lâm" đều thành `huyện A`. Như vậy người đọc vẫn biết các cơ quan đó cùng thẩm quyền.

**Tổ chức** chỉ còn tổ chức ngoài nhà nước. Tên nhãn làm theo Nghị quyết 03/2017/NQ-HĐTP: giữ loại hình, thay tên riêng bằng chữ cái đầu ("Công ty TNHH Bình Minh" → `Công ty TNHH B`).

**Blocked by:** 21

**Status:** in-progress

Khu vực:
- [x] Đề xuất Khu vực sau Công an ("Công an xã Phú Minh"), Cơ quan điều tra ("Cơ quan CSĐT Công an huyện Gia Lâm", "Cơ quan An ninh điều tra…", cơ quan điều tra của VKS, Quân đội), Nhà tạm giữ, Trại tạm giam thuộc Công an, và Ủy ban nhân dân. Tòa án, VKS, Thi hành án vẫn như cũ
- [x] Phải có từ chỉ cấp (xã, phường, thị trấn, huyện, quận, thị xã, thành phố, khu vực…) ngay sau tên cơ quan. "anh Công an xã" hay "Trường THCS Phú Minh" không phải Khu vực. Cấp tỉnh đứng riêng ("Công an tỉnh Bắc Ninh") vẫn không che
- [x] Cơ quan nhà nước khác (Chi cục Thuế, Phòng…, Văn phòng đăng ký đất đai, trạm y tế, trường công lập có từ chỉ cấp): không tự nhận diện. Người dùng bôi đen địa danh, chọn Khu vực, và Thực thể đó gộp vào Khu vực cùng nơi đã có (cùng Tên nhãn)
- [x] Cùng một nơi đứng sau bất kỳ cơ quan nào là một Thực thể. Các cách viết của cùng một nơi mà Khu vực đang nhận ra được thì vẫn nhận ra như cũ

Tổ chức:
- [x] Đề xuất Tổ chức: Công ty, Doanh nghiệp tư nhân, Hợp tác xã, và thêm **Ngân hàng**. Lấy cả cụm, kể cả chi nhánh ("Ngân hàng TMCP Ngoại thương Việt Nam chi nhánh Gia Lâm" → `Ngân hàng TMCP N`)
- [x] Tên nhãn = loại hình đúng như chữ trong văn bản ("Công ty TNHH", "Công ty cổ phần", "Hợp tác xã", "Ngân hàng TMCP"…) + chữ cái đầu của từ đầu tiên sau loại hình, viết hoa không dấu ("Công ty TNHH Xây dựng Hùng Vương" → `Công ty TNHH X`). Trùng chữ cái thì thêm số theo thứ tự xuất hiện (`Công ty TNHH B1`, `Công ty TNHH B2`). Tổ chức Giữ lại hoặc có Tên nhãn tuỳ chỉnh không chiếm chữ cái
- [x] Tổ chức người dùng tạo tay: nhận loại hình từ đầu Giá trị gốc như trên. Không nhận ra loại hình thì dùng `Tổ chức #1` (mặc định tự chọn, chưa hỏi người dùng)
- [x] Lớp chữ của Bản đã che đọc ra Tên nhãn. Kiểm tra Rò rỉ không báo nhầm `Công ty TNHH B` là gần giống "Công ty TNHH Bình Minh" (cùng kiểu ngoại lệ đã làm cho Che Tên gọi ở ticket 20, chỉ áp đúng vị trí chữ cái), có test
- [x] Test ở engine
- [ ] Phần giao diện kiểm tra tay. Sau khi người dùng làm lại Dữ liệu chuẩn thì đo lại bằng `hoso eval`

## Comments

- 2026-12-10, quyết định khi đặt ticket (grill với người dùng):
  - Ban đầu người dùng muốn "chỉ cơ quan tư pháp" là Khu vực, còn cơ quan khác vào Tổ chức. Sau đó người dùng chọn cho cùng địa danh dùng chung chữ cái ("khi xem, người ta còn biết cùng khu vực, cùng thẩm quyền"). Vì vậy phần địa danh của mọi cơ quan nhà nước được xử lý như Khu vực, và Tổ chức chỉ còn tổ chức ngoài nhà nước.
  - Ngân hàng, doanh nghiệp nhà nước (Agribank…) là Tổ chức, vì là doanh nghiệp chứ không phải cơ quan. Chi nhánh của Tổ chức bị che chung với cả cụm, không dùng chữ cái của Khu vực, vì chi nhánh không nói gì về thẩm quyền.
  - Chữ cái của Tổ chức lấy theo tên thật (Nghị quyết 03, Điều 7: "Công ty TNHH Bình Minh" → "Công ty TNHH B"), giống cách Che Tên gọi làm cho Người. Không dùng dãy A, B, C theo thứ tự xuất hiện.
  - Khu vực vẫn đánh chữ cái theo cấp như cũ (`xã A`, `huyện A`).
- 2026-12-10, trước khi làm: test ở ba chỗ (người dùng chọn): `suggest()` (Khu vực sau các cơ quan, Ngân hàng), `Case::entities()` (Tên nhãn, cùng nơi một Thực thể), `find_leaks()` (không báo nhầm Tên nhãn Tổ chức).
- Cách làm:
  - Khu vực: thêm "Công an", "Ủy ban nhân dân"/"UBND", Tòa án, Viện kiểm sát, Cơ quan điều tra quân sự vào `jurisdiction::CUES`. Cơ quan Cảnh sát/An ninh điều tra, Nhà tạm giữ, Trại tạm giam đều có "Công an" ngay trước địa danh. Địa danh vẫn phải có chữ chỉ cấp như trước; khu vực quân sự dừng trước "Quân khu".
  - Cùng một nơi: `Target::New` Khu vực và Đề xuất Khu vực gắn vào Khu vực đã có cùng nơi (khoá `jurisdiction::key`). Người dùng đánh dấu tay một nơi đang Giữ lại thì cả Khu vực được che lại. App chỉ đặt Tên nhãn tuỳ chỉnh, Nhãn che tự đặt khi thật sự tạo Thực thể mới (không xoá Tên nhãn tuỳ chỉnh của Khu vực đã có).
  - Tổ chức: thêm "Ngân hàng" (trừ Ngân hàng Nhà nước: cơ quan nhà nước), chi nhánh ("chi nhánh", "Chi nhánh", "- chi nhánh huyện …", "chi nhánh Sở giao dịch 1"). Tên nhãn trong `organization.rs`: loại hình như viết (danh sách `FORMS`, dài trước) và chữ cái đầu của chữ sau loại hình. Dùng chung cách đánh số với Che Tên gọi (`Case::letter_label`); so trùng không phân biệt hoa/thường, dấu ("Công ty TNHH B" và "CÔNG TY TNHH B" là trùng).
  - Kiểm tra Rò rỉ: ngoại lệ có sẵn của Che Tên gọi (từ cuối thành chữ cái đầu của nó) đã đúng cho Tổ chức tên một chữ; tên nhiều chữ thì Tên nhãn ngắn hơn giá trị nên không bị tìm ra. Chỉ đổi tên hàm, thêm test.
- Sửa theo review: chữ thường "thôn" trong tên tổ chức nuốt mất Địa chỉ sau nó (giờ chỉ nhận sau "nông"); "Trưởng Công an xã Nguyễn Văn Hùng" thành Khu vực (giờ tên ba chữ có "Văn"/"Thị" ở giữa là người); "Long An" khớp gần đúng "công an" (giờ "Công an" phải khớp đúng); app ghi đè Tên nhãn tuỳ chỉnh khi gộp Khu vực; trùng chữ cái khác hoa/thường; "Chi nhánh" viết hoa; Ngân hàng Nhà nước; thiếu cơ quan quân sự.
- Cố ý giữ:
  - Đổi Nhãn che của một Thực thể sang Khu vực (bút chì) không tự gộp vào Khu vực cùng nơi: người dùng "Gộp vào…".
  - "khu vực 1" quân sự và "khu vực 1" của Tòa án nhân dân cùng một Hồ sơ thì thành một Thực thể (khoá Khu vực chỉ so số khu vực); hiếm gặp.
  - "Cơ quan điều tra hình sự Quân khu 7", "… Bộ Quốc phòng" không có chữ chỉ cấp nên không che.
  - Chọn cả cụm "Chi cục Thuế huyện Gia Lâm" làm Khu vực thì không gộp với "huyện Gia Lâm" (khoá chỉ bỏ tên Tòa án, VKS, Công an, UBND ở đầu); hướng dẫn là chỉ bôi đen địa danh.
