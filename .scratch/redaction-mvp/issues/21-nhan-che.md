# 21: Nhãn che: đổi tên, gộp còn 8 mục, che tay Con dấu, chữ ký

**What to build:** "Loại thực thể" đổi thành **Nhãn che** ở mọi chỗ người dùng nhìn thấy. Danh sách gọn lại còn 8 Nhãn che, theo đúng thứ tự: Tên người, Địa chỉ, Số văn bản, Giấy tờ, Khu vực, Tổ chức, Con dấu, chữ ký, Khác. Giấy tờ gom mọi số, mã định danh (tài khoản, biển số, điện thoại, email, số khung, số máy, IMEI). Ngày sinh không còn được che mặc định. Vùng che vẽ tay có thể mang Nhãn che Con dấu, chữ ký. Định nghĩa từng thuật ngữ nằm trong `GLOSSARY.md`.

**Blocked by:** None (can start immediately)

**Status:** in-progress

- [x] Giao diện dùng **Nhãn che**, **Tên nhãn**, **Nhãn che tự đặt** (thay Tên loại của Khác) và **Tên nhãn tuỳ chỉnh**, trong menu bôi đen chữ, danh sách Thực thể, thẻ Tìm, Cài đặt và Bảng đối chiếu. Không còn chữ "Loại" ở đâu
- [x] Mọi danh sách Nhãn che theo một thứ tự: Tên người → Địa chỉ → Số văn bản → Giấy tờ → Khu vực → Tổ chức → Con dấu, chữ ký → Khác. Bảng đối chiếu cũng xếp nhóm theo thứ tự này
- [x] Danh sách hiện "Tên người", còn Tên nhãn trên Bản đã che vẫn là `Người #1`. Che Tên gọi (`B`, `D1`) giữ nguyên
- [x] Giấy tờ: Đề xuất tài khoản, biển số, điện thoại, email, số khung, số máy, IMEI đều ra Giấy tờ và dùng chung một dãy số (`Giấy tờ #1`, `Giấy tờ #2`…). Số khung, số máy, IMEI không còn là Khác
- [x] Bỏ Ngày sinh, Liên lạc, Biển số, Tài khoản khỏi engine và giao diện
- [x] Khác: bắt buộc gõ Nhãn che tự đặt như cũ, Lan truyền như cũ. Năm sinh che tay vào Khác vẫn Lan truyền sang những chỗ cùng số (đã chấp nhận, người dùng xoá chỗ thừa khi Duyệt)
- [x] Vùng che vẽ tay: ở thẻ "Đang chọn", ngoài "Gắn vào Thực thể" còn chọn được Nhãn che **Con dấu, chữ ký**. Vùng che in `Con dấu, chữ ký`, không đánh số, không vào Bảng đối chiếu, và lớp chữ chỗ đó đọc ra `Con dấu, chữ ký`. Mặc định vẫn là ô đen không chữ. Gắn hay bỏ Nhãn che đều Undo/Redo được
- [x] Cài đặt "tự nhận diện" gồm Tên người, Địa chỉ, Số văn bản, Giấy tờ, Khu vực, Tổ chức. Mặc định vẫn chỉ bật Tên người và Khu vực. Cài đặt đã lưu mà có bật Liên lạc, Biển số hay Tài khoản thì bật Giấy tờ; mục cũ khác thì bỏ qua
- [x] Mỗi Nhãn che mới có một màu chấm riêng. Con dấu, chữ ký cũng có màu
- [x] Dữ liệu chuẩn (`.truth.json`) có Nhãn che cũ thì mở ra báo lỗi rõ ràng, ví dụ "Dữ liệu chuẩn theo Nhãn che cũ, cần làm lại", không tự chuyển (người dùng sẽ làm lại hết). Tính cả Khác "Số khung", "Số máy", "IMEI" (hướng dẫn cũ bảo đánh dấu vào Khác)
- [x] Viết lại `docs/huong-dan-du-lieu-chuan.md` theo 8 Nhãn che và chữ trên giao diện mới. Sửa dòng thuật ngữ trong `spec.md`
- [x] Test ở engine
- [ ] Phần giao diện kiểm tra tay trong app (đã xem trên bản xem trước với dữ liệu giả)

## Comments

- 2026-12-10, quyết định khi đặt ticket (grill với người dùng):
  - "Nhãn che" là nhóm (Tên người, Địa chỉ…), "Tên nhãn" là chuỗi in trên Vùng che (`Người #1`, `B`). Bỏ hẳn chữ "Nhãn" đứng một mình vì dễ lẫn.
  - Tên trong code giữ nguyên (`EntityType`, `Label`, `category`, `custom_label`). Chỉ đổi chữ người dùng nhìn thấy và tài liệu.
  - Con dấu, chữ ký là hình, không có chữ OCR, nên không phải Thực thể: không có Giá trị gốc, không đánh số. Một Tên nhãn chung cho cả hai, vì dấu thường đóng đè lên chữ ký và một Vùng che phủ cả hai. Chữ quanh chỗ ký ("Thẩm phán Nguyễn Văn A") vẫn là Tên người.
  - Không cần đọc Dữ liệu chuẩn cũ, vì người dùng sẽ làm lại.
- Lưu ý khi viết lại hướng dẫn Dữ liệu chuẩn: bản hiện tại bảo đánh dấu "thị xã Sơn Tây" trong thân bài là Khu vực. Điều này trái với `GLOSSARY.md`: địa danh đứng riêng trong thân bài không phải Khu vực. Viết theo `GLOSSARY.md`. Phạm vi Khu vực và Tổ chức mới thuộc ticket 22, nên hướng dẫn phần đó viết theo ticket 22.
- 2026-12-10, trước khi làm: test ở bốn chỗ (người dùng chọn): `suggest()` (gộp Giấy tờ), `Case::entities()` (thứ tự Nhãn che, số), `ReviewState::redaction_plan()` (Con dấu, chữ ký), `GroundTruth::from_json` (báo lỗi file cũ).
- Cách làm:
  - Thứ tự khai báo của `EntityType` là thứ tự Nhãn che ở mọi danh sách (Thực thể, Bảng đối chiếu, `hoso eval`, Cài đặt, menu). `EntityType::name()` là tên hiện trong danh sách ("Tên người"); `label_prefix()` vẫn là phần chữ của Tên nhãn (`Người`).
  - Bỏ `BirthDate`, `Contact`, `LicensePlate`, `BankAccount` khỏi engine. Luật nhận diện điện thoại, email, tài khoản, biển số, số khung, số máy, IMEI ra `IdNumber`. Không còn luật nào gắn Nhãn che tự đặt, nên bỏ luôn `category` của Đề xuất. Quy tắc riêng của Ngày sinh (không gộp, không Lan truyền theo giá trị) cũng bỏ: năm sinh che tay vào Khác thì Lan truyền như mọi giá trị khác.
  - Con dấu, chữ ký: `ManualRegion.seal` (JSON `seal`, mặc định `false`), Tên nhãn `SEAL_LABEL`. Kế hoạch xuất nới Vùng che cho vừa chữ (khi đã có OCR); lớp chữ đặt Tên nhãn ở từ OCR đầu tiên dưới Vùng che, không có từ nào (chữ ký là hình) thì thêm một từ đúng chỗ đó theo thứ tự đọc. Giao diện: ô "Con dấu, chữ ký" ở thẻ "Đang chọn" của Vùng che vẽ tay (gửi lại Vùng che qua `update_manual_region`), trang hiện chữ trên Vùng che.
  - Cài đặt "tự nhận diện" bỏ Khác (không còn luật Đề xuất Khác). Cài đặt đã lưu có Liên lạc, Biển số, Tài khoản thì bật Giấy tờ; tên không còn thì bỏ, vì engine không nhận tên lạ.
  - Màu: Số văn bản tím, Tổ chức xanh lá (trước đây xám, vàng nâu, dễ lẫn với Khác, Giấy tờ), Con dấu, chữ ký hồng.
  - Bảng đối chiếu: cột "Tên nhãn, Nhãn che, Nhãn che tự đặt, Giá trị gốc, Giữ lại, Số Lần nhắc"; ô Nhãn che dùng tên trong danh sách ("Tên người").
- Sửa theo review: lỗi trùng Tên nhãn tuỳ chỉnh còn chữ "Nhãn" đứng một mình; `hoso eval` phần sót/thừa còn in "Người"; Dữ liệu chuẩn có Khác "Số khung/Số máy/IMEI" chưa báo lỗi; chú thích còn thuật ngữ cũ hay đã sai (`LabeledRegion.label`, `Suggestion.category`); màu dễ lẫn; thêm test bỏ Con dấu, chữ ký rồi Hoàn tác.
- Cố ý giữ:
  - `SEAL_LABEL` có ở cả engine và `engine.ts` (giao diện vẽ chữ lên Vùng che vẽ tay khi Duyệt, giống các chữ giao diện khác).
  - Ô "Con dấu, chữ ký" đứng riêng ở thẻ "Đang chọn", không nằm trong danh sách Nhãn che của Thực thể (nó không phải Nhãn che của Thực thể).
  - Vùng che Con dấu, chữ ký chỉ được nới cho vừa chữ khi đã có OCR (cần bề ngang trang); trên trang khi Duyệt vẫn hiện đúng cỡ đã vẽ.
  - Chú thích của Lan truyền vẫn nói Khu vực là địa danh sau Tòa án, VKS, Thi hành án: đổi cùng ticket 22.
