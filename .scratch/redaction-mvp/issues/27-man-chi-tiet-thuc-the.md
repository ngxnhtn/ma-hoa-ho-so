# 27: Màn chi tiết Thực thể: ngữ cảnh Lần nhắc, sửa tại chỗ, nối với trang

**What to build:** Mở một Thực thể hiện xổ ra ngay trong danh sách. Các Lần nhắc chỉ có chữ và số trang, ví dụ "Phạm Quốc Dũng" ba lần y hệt nhau, nên không có ngữ cảnh để duyệt đúng sai. Muốn sửa thì phải mở một form riêng. Bấm ô che trên trang cũng không đưa danh sách tới Thực thể đó. Ticket này thay phần xổ ra bằng một màn chi tiết riêng trong cột.

**Blocked by:** 26

**Status:** in-progress

Màn chi tiết:
- [x] Bấm một Thực thể thì màn chi tiết thay chỗ danh sách. Có nút quay lại, vị trí "3/9" và ‹ › để sang Thực thể trước hoặc sau, theo đúng cách đang lọc, xếp. Esc để quay lại. Quay lại thì danh sách ở đúng chỗ đang cuộn
- [x] Đầu màn: Giá trị gốc (hiện đủ), "Từ Đề xuất" khi Thực thể do Đề xuất tạo. Nhãn che, Nhãn che tự đặt (Khác), Tên nhãn tuỳ chỉnh và Che / Giữ lại sửa ngay tại đây; bỏ form Sửa riêng. Tên nhãn trùng thì báo lỗi, không đổi gì
- [x] Gộp vào…, Xoá Thực thể ở đầu màn
- [x] Lần nhắc (Cần duyệt lên đầu): trang, khoảng 6 từ trước và sau, chữ của Lần nhắc tô như ô che. Bấm thì nhảy tới và chọn Lần nhắc đó trên trang. Mỗi Lần nhắc có nút Bỏ; Lần nhắc Cần duyệt có nút Đúng. Chọn các ô để Tách

Nối trang với cột:
- [x] Bấm một ô che trên trang thì cột sang tab Thực thể, mở màn chi tiết của Thực thể đó và tô Lần nhắc vừa bấm. Thẻ "Đang chọn" ở đầu cột chỉ còn dùng cho Vùng che vẽ tay

Kiểm tra:
- [x] Test ở engine: ngữ cảnh của Lần nhắc (từ trước, sau trong cùng trang; dấu câu dính vào từ; Lần nhắc ở đầu, cuối trang; Lần nhắc vẽ tay)
- [ ] Soát trên bản preview, rồi người dùng kiểm tra tay trong app thật

## Comments

- 2026-12-11, quyết định khi đặt ticket (grill với người dùng): màn chi tiết thay chỗ danh sách, không xổ ra tại chỗ; ngữ cảnh Lần nhắc cần engine gửi thêm.
- 2026-12-11, cách làm:
  - Engine: `Mention::context` trả về `MentionContext { before, after }`: tới 6 từ mỗi bên trên cùng trang, kể cả phần dính liền ("(" của "(Bình", "," của "Dũng,"), để `before + chữ + after` đọc đúng như Tài liệu. Lần nhắc vẽ tay tính từ các từ OCR nằm dưới Vùng che; không có từ nào thì không có ngữ cảnh. Gửi lên giao diện qua `MentionView.before`, `after`.
  - Giao diện: `EntityDetail.tsx`. Đổi Nhãn che thì lưu ngay; chọn Khác mà chưa có Nhãn che tự đặt thì chờ gõ xong (Enter, rời ô) mới lưu. Tên nhãn lưu khi Enter hay rời ô; Esc trả lại giá trị đã lưu. Lỗi (Tên nhãn trùng) hiện dưới các nút, chữ đang gõ còn nguyên.
  - Mở từ danh sách thì con trỏ phím vào màn chi tiết (Esc dùng được ngay); mở từ trang thì không lấy con trỏ phím khỏi trang. Quay lại thì danh sách ở đúng chỗ cuộn (cả khi màn chi tiết mở từ trang) và con trỏ phím ở dòng vừa xem.
  - Thực thể mở từ trang mà không có trong danh sách đang lọc thì không có vị trí, ‹ › mờ.
  - Mở một Thực thể mà trang đang xem không có Lần nhắc nào của nó thì sang trang đầu tiên có; có thì ở lại trang.
  - `GLOSSARY.md`: Cần duyệt đứng đầu các Lần nhắc của Thực thể và lọc riêng được (trước ghi "được đưa lên đầu khi Duyệt", giờ danh sách không kéo Thực thể lên đầu nữa).
  - Đã soát trên preview: bấm ô che "Người #4" trên trang thì mở Trần Văn Cường (4/15) và tô Lần nhắc đó; Trần Văn Bình có Lần nhắc Cần duyệt ở đầu với nút Đúng; Esc quay lại danh sách.
