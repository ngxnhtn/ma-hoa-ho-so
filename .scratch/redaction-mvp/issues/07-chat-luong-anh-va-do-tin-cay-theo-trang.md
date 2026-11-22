# 07: Chất lượng ảnh và độ tin cậy theo trang

**What to build:** Trước khi OCR, ảnh trang được tiền xử lý: chỉnh nghiêng, khử nhiễu, nhị phân hoá, nâng độ phân giải nếu dưới 300dpi (để xử lý cả ảnh chụp điện thoại). Mỗi trang có độ tin cậy OCR. Trang có độ tin cậy thấp được gắn cờ Cần duyệt trên ảnh thu nhỏ ở cột trái và xếp lên đầu; trang gần như không đọc được thì đánh dấu "cần che tay" và phần mềm không đoán. Các trang được xử lý song song, trang nào xong thì duyệt được ngay. Dấu mộc, chữ viết tay và chữ ký bị bỏ qua khi nhận diện.

**Blocked by:** 02

**Status:** bỏ (wontfix)

- [ ] Ảnh thu nhỏ hiện cờ Cần duyệt và "cần che tay"
- [ ] Dưới 5 giây/trang trên laptop bình thường; tài liệu ~200 trang không bị treo hay hết bộ nhớ
- [ ] Người dùng duyệt được trang 1 trong khi các trang sau vẫn đang xử lý
- [ ] Có ít nhất một mẫu ảnh chụp điện thoại để test (tự tạo, không dùng dữ liệu thật trong git)
- [ ] Độ phân giải gốc tính đúng cả khi ảnh scan được đặt xoay 90° trong PDF; trang không có ảnh nào thì dùng mặc định 300dpi (để lại từ review ticket 01)

## Comments

- 2026-11-22: người dùng quyết định bỏ ticket này, giả định đầu vào là bản scan 300dpi từ máy scan. Không tiền xử lý ảnh, không chấm độ tin cậy OCR theo trang, không cờ "cần che tay", không cột ảnh thu nhỏ. Spec và GLOSSARY (Cần duyệt) đã sửa theo.
