# Spec: Quản lý người (vai trò + màu che)

Người dùng duyệt án chủ yếu xoay quanh **Người**: ai là bị can, bị hại, nhân chứng, và tìm họ cho nhanh giữa hàng chục Thực thể. Spec này gồm ba phần đã chốt với người dùng (grill 2026-12-14, đủ 13 câu): thẻ Người ở cột phải, Vai trò lưu trong Hồ sơ, và Màu che từng Thực thể. Thuật ngữ theo `GLOSSARY.md` (Vai trò, Người chờ, Màu che).

## Không làm
- Phần mềm **không tự đoán vai trò** từ văn bản; chỉ người dùng gán, hoặc nở từ Người chờ.
- Vai trò **không đổi cách che, Tên nhãn, và không in lên Bản đã che**.
- Không color wheel, không mã màu tự gõ; chỉ 5 preset.
- Không vai trò theo từng Lần nhắc (một Người một vai cho cả Hồ sơ; trường hợp hiếm thì tách Thực thể).

## Thẻ Người ở cột phải
- Cột phải có bốn thẻ: Thực thể (giữ nguyên, hiện toàn bộ) | **Người** | Chưa chắc | Tìm để che. Thẻ Người = danh sách Thực thể lọc sẵn Nhãn Tên người, tái dùng hàng, tìm/lọc, màn chi tiết, gộp/tách hiện có, thêm dropdown Vai trò và form Người chờ.
- Quyết định kiến trúc UI (chốt Q5, Q11): **không popup** (che văn bản, trái quyết định ticket 29); nút toolbar chỉ là lối vào + huy hiệu đếm số Người, giống pattern ribbon Chưa chắc.
- Dropdown Vai trò ngay trên mỗi dòng thẻ Người (gán hàng loạt nhanh), đồng thời hiện/sửa trong màn chi tiết Thực thể.

## Vai trò
- Bộ sẵn theo tố tụng (bị can, bị hại, nhân chứng, người làm chứng, người tiến hành tố tụng…) + người dùng tự thêm vai trò mới (án dân sự, hôn nhân, kinh doanh cần nguyên đơn/bị đơn…).
- Lưu thật trong kho theo Hồ sơ, theo Hoàn tác (một lần gán = một bước Hoàn tác), có migration cho Hồ sơ cũ (thiếu vai trò = trống, thiếu màu = mặc định).
- Bảng đối chiếu (XLSX/CSV/TXT) thêm cột Vai trò; bảng này giữ kín như hồ sơ gốc nên vai trò không lộ ra ngoài.

## Người chờ (ghi tên trước, thêm PDF sau)
- Trong thẻ Người có form "Tên + Vai trò → Thêm", dùng được cả khi Hồ sơ chưa có Tài liệu nào.
- Mỗi lần thêm Tài liệu (OCR xong), tìm mỗi Người chờ theo đúng luật Che đồng loạt (khớp nguyên giá trị, không dấu, chịu lỗi OCR, Tên gọi); trúng Lần nhắc nào thì nở thành Thực thể mang Vai trò đó, hết chờ.
- Người chờ chưa trúng vẫn nằm chờ, hiện riêng dưới danh sách ("Chưa thấy trong Tài liệu nào"); không phải Thực thể nên không bị luật Thực thể rỗng tự bỏ.

## Màu che
- Mỗi Thực thể một Màu che, đổi trong màn chi tiết (5 preset, không wheel). Mặc định: Người vàng, mọi Nhãn che khác đen.
- Preset (subset Okabe-Ito, phân biệt được với người mù màu): Đen, Vàng `#F0E442`, Xanh dương, Đỏ son `#D55E00`, Xanh lá `#009E73`. Mỗi màu chốt sẵn chữ Tên nhãn đen/trắng sao cho tương phản ≥ 4.5:1 (nền tối chữ trắng, nền vàng chữ đen — đen trên `#F0E442` đạt 15.9:1); hex cuối kèm test tương phản khi thi công.
- Một mô hình cho cả màn hình (ô trên trang, chấm type-dot, LabelChip) lẫn Bản đã che xuất ra (ô tô đặc + Tên nhãn). Ô Chưa chắc giữ nguyên viền đứt hổ phách + "?" để không lẫn ô vàng đặc; vệt con dấu giữ màu đỏ riêng.
- In trắng đen vẫn che kín vì ô tô đặc.

## Kiểm tra khi xong
- Hồ sơ trống: ghi 3 Người chờ kèm vai trò → thêm PDF có 2 người trong đó → 2 Thực thể tự nở đúng vai trò, 1 người còn chờ.
- Đổi màu một Người sang xanh → ô trên trang, Tên nhãn, và ô trong PDF xuất ra đều xanh, chữ đọc được; in trắng đen (hoặc xem grayscale) vẫn che kín.
- Mở Hồ sơ cũ (trước migration): vai trò trống, màu về mặc định, mọi thứ khác nguyên vẹn.
- Bảng đối chiếu có cột Vai trò; Bản đã che không chỗ nào lộ vai trò.
