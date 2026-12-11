# 26: Danh sách Thực thể dễ duyệt: lọc, xếp, nhóm

**What to build:** Cột phải hiện khó dùng khi Tài liệu có 18–42 Thực thể (đếm trên 6 file Dữ liệu chuẩn thật). Không lọc được, không đổi thứ tự được, nhóm không thu gọn được, và Cần duyệt kéo Thực thể ra khỏi nhóm của nó. Mỗi dòng nhét chấm màu, Tên nhãn, Giá trị gốc, ✨, ⚠ và số vào cột 360px, nên chữ bị cắt. Vùng che vẽ tay và Con dấu, chữ ký không có trong cột. Ticket này làm lại danh sách để dễ nhìn, tìm, xếp và duyệt.

**Blocked by:** 25

**Status:** in-progress

Đầu danh sách:
- [x] Ô lọc theo Giá trị gốc, Tên nhãn và chữ của Lần nhắc, không phân biệt dấu ("hung" ra "Hùng"). Đang gõ chữ thì mọi nhóm mở ra, để không có kết quả nào bị nhóm thu gọn che mất
- [x] Cuối kết quả lọc luôn có dòng "Tìm “…” trong văn bản để che…": bấm thì sang tab Tìm để che và tìm luôn chữ đó. Tab Tìm để che giữ nguyên
- [x] Chip lọc, chọn một chip mỗi lúc, dùng chung với ô lọc: Tất cả · ⚠ Cần duyệt · Trang này (Thực thể có Lần nhắc ở trang đang xem) · Giữ lại. Chip có số đếm
- [x] Ô Xếp: Theo Nhãn che (mặc định, chia nhóm, trong nhóm theo thứ tự xuất hiện) · Theo thứ tự xuất hiện (danh sách phẳng) · Nhiều Lần nhắc nhất trước. Nhớ cho mọi Tài liệu
- [x] Cách che Người thành ô chọn nhỏ, cùng hàng với ô Xếp (thay cho hàng nút ở đầu cột)

Danh sách:
- [x] Nhóm theo Nhãn che thu gọn, mở ra được; tiêu đề nhóm dính ở đầu khi cuộn, ghi số Thực thể đang hiện
- [x] Cần duyệt nằm tại chỗ: Thực thể Cần duyệt ở luôn trong nhóm Nhãn che của nó, kèm ⚠ và số. Bỏ hộp vàng "Cần duyệt" ở đầu
- [x] Một dòng Thực thể: Giá trị gốc là chữ chính, hiện đủ (dài thì xuống dòng); Tên nhãn bên phải trong ô tối giống ô che trên trang; dòng phụ "4 Lần nhắc · tr. 1, 2". Thực thể Giữ lại: ô tối thay bằng chữ "Giữ lại" viền nhạt. Bỏ ✨ khỏi dòng (chuyển vào màn chi tiết, ticket 27). Nút Giữ lại và Xoá hiện khi rê chuột
- [x] Nhóm cuối "Vùng che không gắn Thực thể": Vùng che vẽ tay và Vùng che con dấu, mỗi dòng ghi "Con dấu, chữ ký" hay "Ô đen không chữ" và trang; bấm thì nhảy tới trang và chọn Vùng che đó
- [x] ↑↓ đi giữa các dòng

Cột:
- [x] Kéo mép trái của cột để đổi bề rộng (300–640px), nhớ cho lần sau, chung cho mọi tab

Kiểm tra:
- [x] Test ở engine: thứ tự xuất hiện của Thực thể trên cả Tài liệu (khác Nhãn che vẫn so được)
- [ ] Soát trên bản preview, rồi người dùng kiểm tra tay trong app thật

## Comments

- 2026-12-11, quyết định khi đặt ticket (grill với người dùng): chia cột phải thành ticket 26 (danh sách), 27 (màn chi tiết), 28 (chọn nhiều, để sau). Lọc theo Nhãn che bằng cách thu gọn nhóm, không thêm chip theo Nhãn che. Cách che Người không đặt vào tiêu đề nhóm Tên người, vì xếp phẳng thì không có nhóm đó. Vùng che không gắn Thực thể là một nhóm, không thêm tab riêng.
- 2026-12-11, cách làm:
  - Engine: `LabeledEntity.appearance` là thứ tự xuất hiện đầu tiên của Thực thể trên cả Tài liệu (0 là sớm nhất), tính bằng chính vị trí đọc dùng để đánh số Tên nhãn. Gửi lên giao diện qua `EntityView.appearance` để xếp phẳng; danh sách vẫn nhận theo Nhãn che rồi thứ tự xuất hiện như trước.
  - Giao diện: `EntityPanel.tsx` thay `EntityList.tsx`. Lọc so chữ đã bỏ dấu, chữ thường (đ = d) trên Giá trị gốc, Tên nhãn, Nhãn che tự đặt và chữ của Lần nhắc. Chip đếm trên mọi Thực thể (không theo ô lọc), "Tất cả" và "Trang này" tính cả Vùng che không gắn Thực thể. Nhóm thu gọn là trạng thái riêng từng tab; đang gõ lọc thì tiêu đề nhóm mờ và mọi nhóm mở.
  - Dòng "Tìm “…” trong văn bản để che…": chữ gõ không dấu thì Tìm để che bật luôn Bỏ qua dấu, để "binh" tìm ra "Bình" như ở ô lọc.
  - Cách xếp, bề rộng cột lưu trong `sidePrefs.ts` (localStorage `xep-thuc-the`, `be-rong-cot-phai`). Bề rộng là biến CSS `--sidebar-width` trên trang, nên kéo ở một tab thì mọi tab đổi theo. Mép kéo nhận cả ← → khi đang chọn; phím mũi tên ở đó không lật trang.
  - Preview (`fakeBackend`) thêm 6 Thực thể giả ở trang 2 (Giấy tờ, Tổ chức…), thứ tự xuất hiện và ngữ cảnh Lần nhắc.
  - Đã soát trên preview: lọc "binh" ra Bình, An Bình, Bình Minh; chip Cần duyệt; xếp theo thứ tự xuất hiện; vẽ Vùng che thì hiện ở nhóm cuối, bấm thì chọn; kéo cột 360 → 460px, tải lại vẫn giữ; tiêu đề nhóm dính khi cuộn.
