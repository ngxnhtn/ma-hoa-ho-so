# 23: Tự che con dấu đỏ

**What to build:** Trên bản scan màu, phần mềm tự tìm các con dấu đỏ và đặt lên mỗi con dấu một Vùng che mang Nhãn che **Con dấu, chữ ký** (ticket 21). Người dùng duyệt như các Đề xuất khác: giữ, chỉnh cỡ hoặc xoá. Làm bản màu trước, vì phần lớn bản scan người dùng nhận được là bản màu. Bản xám và đen trắng để sau.

**Blocked by:** 21

**Status:** todo

- [ ] Tìm vệt đỏ: lọc điểm ảnh theo sắc đỏ, độ bão hoà đủ cao, rồi gom các điểm liền nhau thành từng vệt
- [ ] Giữ những vệt hình tròn hoặc bầu dục, có cỡ như con dấu thật (khoảng 3,5–4,5 cm, tính theo dpi của trang)
- [ ] Mỗi con dấu tìm được thành một Vùng che Con dấu, chữ ký, phủ hết vệt đỏ và một lề nhỏ. Bật hoặc tắt trong Cài đặt "tự nhận diện" như các Nhãn che khác
- [ ] Đo trên các Tài liệu thật của người dùng: bao nhiêu con dấu tìm được, bao nhiêu chỗ bắt nhầm
- [ ] Test ở engine bằng ảnh tổng hợp (vòng tròn đỏ, chữ đỏ không phải dấu, bản xám không có dấu)

## Câu hỏi còn mở (hỏi người dùng trước khi làm)

- **Chữ ký thò ra ngoài dấu:** dấu đóng đè lên một phần chữ ký, còn phần chữ ký mực xanh hoặc đen nằm ngoài vòng đỏ. Nới ô theo nét mực sát bên, hay để người dùng tự kéo rộng?
- **Dấu tên, dấu chức danh:** con dấu chữ nhật màu đỏ ("THẨM PHÁN", "Nguyễn Văn A") ghi thẳng tên người. Có che không, và dùng Nhãn che nào?
- **Dấu giáp lai, dấu treo:** dấu giáp lai chỉ còn nửa vòng ở mép trang, dấu treo ở góc trên trang đầu. Có che không?
- **Chữ đỏ khác:** dấu "BẢN SAO", "MẬT", chữ ký mực đỏ, tiêu đề in đỏ. Bỏ qua thế nào?
- **Tên gọi:** `GLOSSARY.md` định nghĩa Đề xuất là một *Lần nhắc*, nhưng Vùng che con dấu không gắn với chữ nào. Cần đặt tên cho "Vùng che do phần mềm tự đặt", hoặc mở rộng định nghĩa Đề xuất.
- **Bản xám, đen trắng:** không còn màu đỏ. Muốn tìm thì phải dựa vào hình (vòng tròn có chữ chạy quanh), khó hơn và dễ bắt nhầm hơn. Làm thành ticket riêng khi cần.

## Comments

- 2026-12-10, đặt ticket khi grill ticket 21. Người dùng gợi ý dùng màu đỏ của con dấu, và xác nhận phần lớn bản scan là bản màu.
