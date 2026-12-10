# 23: Tự che con dấu đỏ

**What to build:** Trên bản scan màu, phần mềm tự tìm các con dấu đỏ và đặt lên mỗi con dấu một Vùng che mang Nhãn che **Con dấu, chữ ký** (ticket 21). Người dùng duyệt như các Đề xuất khác: giữ, chỉnh cỡ hoặc xoá. Làm bản màu trước, vì phần lớn bản scan người dùng nhận được là bản màu. Bản xám và đen trắng để sau.

**Blocked by:** 21

**Status:** in-progress

- [x] Tìm vệt đỏ: lọc điểm ảnh theo sắc đỏ, độ bão hoà đủ cao, rồi gom các điểm liền nhau thành từng vệt
- [x] Giữ những vệt hình tròn hoặc bầu dục, có cỡ như con dấu thật (khoảng 3,5–4,5 cm, tính theo dpi của trang)
- [x] Mỗi con dấu tìm được thành một Vùng che Con dấu, chữ ký, phủ hết vệt đỏ và một lề nhỏ. Bật hoặc tắt trong Cài đặt "tự nhận diện" như các Nhãn che khác
- [x] Đo trên các Tài liệu thật của người dùng: bao nhiêu con dấu tìm được, bao nhiêu chỗ bắt nhầm
- [x] Test ở engine bằng ảnh tổng hợp (vòng tròn đỏ, chữ đỏ không phải dấu, bản xám không có dấu)
- [ ] Kiểm tra tay trong app; người dùng xem ảnh `hoso seals pdfs --preview <thư mục>` để đếm chỗ bắt nhầm, chỗ sót

## Câu hỏi đã chốt (2026-12-10, người dùng chọn theo đề xuất)

- **Chữ ký thò ra ngoài dấu:** Vùng che phủ vệt đỏ và lề khoảng 10% mỗi bên; phần chữ ký thò xa hơn người dùng tự kéo rộng khi Duyệt. Không tự nới theo nét mực (dễ nuốt dòng họ tên in bên dưới).
- **Dấu tên, dấu chức danh:** che, cùng Nhãn che Con dấu, chữ ký, mỗi dấu một Vùng che: vệt đỏ hình chữ nhật dài khoảng 3–7 cm, cao khoảng 0,5–1,5 cm.
- **Dấu treo, dấu giáp lai:** che cả hai. Dấu giáp lai là vệt đỏ chạm mép trang, cao cỡ con dấu, rộng tới khoảng một nửa.
- **Chữ đỏ khác:** chỉ che vệt đỏ có hình con dấu (tròn, bầu dục, chữ nhật cỡ dấu tên, nửa vòng ở mép trang). Tiêu đề in đỏ, chữ viết tay đỏ, gạch chân đỏ bỏ qua. Dấu "BẢN SAO", "MẬT" cỡ như dấu tên thì bị che thừa, người dùng xoá khi Duyệt.
- **Tên gọi:** Vùng che con dấu là một Đề xuất (`GLOSSARY.md` mở rộng định nghĩa Đề xuất). Sau khi đặt, dùng như Vùng che vẽ tay mang Con dấu, chữ ký: kéo, đổi cỡ, xoá, Hoàn tác.
- **Khi nào chạy:** mục "Con dấu, chữ ký" trong Cài đặt "tự nhận diện", mặc định bật. Chạy khi mở Tài liệu (nếu Tự đề xuất khi mở) và khi bấm Đề xuất. Chỗ người dùng đã xoá thì không đặt lại; chỗ đã có Vùng che (vẽ tay hay của Lần nhắc) thì không đặt thêm.
- **Đo trên Tài liệu thật:** chỉ in số liệu (số dấu mỗi trang, cỡ, vị trí), không mở ảnh trang trong phiên làm việc với Claude. Lệnh `hoso` xuất thêm ảnh xem trước có khung quanh từng dấu để người dùng tự xem trên máy.
- **Bản xám, đen trắng:** để sau, chưa làm ticket.
- **Sau khi đo trên Tài liệu thật (người dùng chọn theo đề xuất):**
  - Dấu tròn nhỏ khoảng 2 cm ở góc trên bên phải hầu hết các trang lẻ: che (cỡ dấu tròn nhỏ nhất hạ xuống 1,3 cm).
  - Vệt đỏ dẹt khoảng 6 × 2–3 cm ở góc trên bên trái trang 1 (dấu "Đến" có khung): che, thêm loại dấu chữ nhật có khung 3–8 × 1,5–4 cm.
  - Dấu giáp lai vỡ thành nhiều mẩu hẹp dọc lề phải: mọi mẩu đỏ trong dải 2 cm sát mép trái hay phải, cách nhau dưới 3 cm theo chiều dọc, gom thành một Vùng che (cao tối đa khoảng một con dấu).

## Comments

- 2026-12-10, đặt ticket khi grill ticket 21. Người dùng gợi ý dùng màu đỏ của con dấu, và xác nhận phần lớn bản scan là bản màu.
- 2026-12-10, trước khi làm: test ở ba chỗ (người dùng chọn): `find_seals` (ảnh tổng hợp), `ReviewState::suggest_seals`, lệnh `hoso seals`.
- Cách làm:
  - `engine/src/seal.rs`: lọc điểm đỏ (kênh đỏ trội, đậm, sắc lệch tới 35°), nới 0,15 cm để gom nét, rồi phân loại từng vệt: tròn hay bầu dục 1,3–5,2 cm có vành đỏ (≥ 40% các hướng, đo ở 85–100% bán kính; chữ ký đè làm đứt vòng nên dấu thật đo được 48–56%), chữ nhật có khung, dấu tên 3–7 × 0,5–1,5 cm, nửa dấu chạm mép trái hay phải, và nhóm mẩu trong dải lề. Lề 10% mỗi bên; Vùng che nằm phần lớn trong Vùng che khác thì bỏ.
  - `Engine::find_seals_in` dựng từng trang ở 100 dpi (khoảng 2 giây cho 8 trang).
  - `ReviewState::suggest_seals`: đặt Vùng che (`ManualRegion` có `seal`, `id` dạng `dau-<số>`); bỏ con dấu mà phần lớn đã nằm dưới một Vùng che, và chỗ đã từng Đề xuất con dấu (người dùng xoá hay kéo đi thì Đề xuất lại không đặt lại). Lúc mở, `Review::start_seals` đặt vào cả lịch sử Hoàn tác, không thành một bước. OCR thất bại vẫn đặt được.
  - App: mục "Con dấu, chữ ký" trong Cài đặt "tự nhận diện" (mặc định bật, lưu riêng); `open_document`, `suggest` nhận thêm `seals`.
  - `hoso seals <thư mục> [--preview <thư mục>]`: in số dấu, cỡ, vị trí từng dấu; `--preview` ghi ảnh mọi trang có khung xanh.
- Đo trên 6 Tài liệu trong `pdfs/` (chỉ số liệu, không mở ảnh): 49 Vùng che. Mỗi Tài liệu có dấu góc trên bên phải ở các trang lẻ, dấu giáp lai ở lề phải các trang lẻ (trang chẵn là bản xám), con dấu ở trang ký (trừ một Tài liệu), dấu "Đến" có khung ở trang 1 của một Tài liệu. Biết là sót: dấu góc trang 1 của `20260527000730` (rất mờ, vành 15%); con dấu trang ký của `20260605151250` (gần như không còn điểm đỏ); vệt đỏ không khung, không vòng 5,7 × 3,0 cm ở trang 1 của `20260527001516` (có thể là chữ viết tay, để nguyên). Chưa đếm được chỗ bắt nhầm: cần người dùng xem ảnh xem trước.
- Sửa theo review: một Lần nhắc nhỏ trong con dấu làm cả con dấu không được che (giờ tính phần con dấu bị phủ); Hoàn tác bước vẽ tay lúc OCR làm mất con dấu đặt lúc mở; lề hai Vùng che chạm nhau thì gộp (giờ chỉ bỏ Vùng che nằm gọn trong Vùng che khác); nhóm mẩu lề không có chiều cao tối đa và còn chấm bẩn; kéo Vùng che con dấu đi rồi Đề xuất lại thì đặt lại chỗ cũ; `--preview` chỉ ghi trang có dấu; dấu tên thu về đúng cỡ đã chốt; nửa dấu chỉ nhận ở mép trái, phải.
- Cố ý giữ:
  - Tiêu đề in đỏ hay chữ viết tay đỏ cỡ đúng 3–7 × 0,5–1,5 cm vẫn bị nhận là dấu tên (chỉ xét khung bao); che thừa, người dùng xoá.
  - Dấu tên sát con dấu dưới 0,3 cm thì nét hai dấu gom thành một vệt: một Vùng che phủ cả hai.
  - Đề xuất con dấu là `seals: bool` đi riêng bên cạnh danh sách Nhãn che (Con dấu, chữ ký không phải Nhãn che của Thực thể).
  - Nút Đề xuất vẫn cần OCR xong (con dấu lúc mở thì không cần).
