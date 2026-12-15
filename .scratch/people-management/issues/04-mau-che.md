# 04: Màu che từng Thực thể

**What to build:** Người dùng chọn màu tô cho từng Thực thể trong 5 preset (không color wheel): Người mặc định vàng chữ đen, mọi Nhãn che khác mặc định đen chữ trắng. Màu áp dụng nhất quán trên ô che ở trang xem, Tên nhãn trong cột, và ô che trong PDF Bản đã che xuất ra; chữ Tên nhãn trên nền ô luôn đọc được. Ô Chưa chắc vẫn nhận ra ngay (viền đứt hổ phách + "?"), không lẫn với ô vàng đặc.

**Blocked by:** 02 (Vai trò của Người).

**Status:** done

- [x] Đổi màu trong màn chi tiết qua 5 preset: Đen, Vàng, Xanh dương, Đỏ son, Xanh lá; một lần đổi là một bước Hoàn tác
- [x] Ô trên trang, Tên nhãn trong cột, và ô trong PDF xuất ra cùng một màu; chữ trên nền ô đủ tương phản đọc ở mọi preset (có kiểm tra tự động)
- [x] Bộ 5 màu phân biệt được với người mù màu thường gặp; in trắng đen (hoặc xem bản xám) ô che vẫn che kín chữ
- [x] Hồ sơ cũ mở lên: màu về đúng mặc định (Người vàng, còn lại đen), mọi công duyệt cũ nguyên vẹn
- [x] Ô Chưa chắc và vệt con dấu nhìn vào vẫn phân biệt được với mọi preset màu

## Comments

- 2026-12-15, xong ticket 04: engine `RedactionColor` 5 preset Okabe–Ito (Đen, Vàng, Xanh dương, Đỏ son, Xanh lá) kèm màu chữ chốt sẵn (tương phản ≥ 4.5:1), `Entity.color` (serde default → hồ sơ cũ về Người vàng/còn lại đen), `set_color` một bước Hoàn tác, `LabeledRegion.color`, xuất PDF tô màu preset + chữ đen/trắng, fingerprint gồm màu + `matches_export`/`legacy_fingerprint` để hồ sơ đã xuất bản cũ không báo "đã sửa" oan và tự nâng cấp vân tay khi mở; Tauri `EntityView.color` + lệnh `set_entity_color`; frontend palette `redactionColors.ts` (Record đủ 5 màu, có `textName`), bảng chọn 5 màu trong màn chi tiết, `LabelChip`/chấm/ô trang tô cùng màu, ô Chưa chắc giữ màu preset + viền đứt hổ phách + "?" (không đổi nền, chữ luôn tương phản), SelectionMenu dùng màu Thực thể; preview giả lập.
- Review 2 trục: Standards 0 lỗi cứng; đã sửa chữ trắng trên nền hổ phách Chưa chắc (giờ dùng màu chữ tương phản của preset, viền đứt giữ cả khi chọn), thêm test split/mọi loại, derive `Ord`, constructor `LabeledRegion::new`, truyền thẳng `onColor`, `setColor` so trước khi báo, fakeBackend helper mặc định, bỏ fallback CSS `.label-chip`. Spec: sửa ô Chưa chắc đồng nhất màu preset + luôn viền đứt; SelectionMenu đồng màu; vân tay xuất tương thích bản cũ + migration khi mở; thêm test CVD (mô phỏng Machado + ΔE Lab), test palette TS khớp engine, test nhãn/xuất mọi preset, test Gray/BlackWhite mọi preset (vùng che đều một màu), test kho cũ đầy đủ; tách giữ màu đã chọn (sửa ý "tách làm mất màu"). Giữ: gộp giữ màu đích/nhận màu nguồn khi đích chưa chọn, `set_color` chỉ nhận preset (không có nút về mặc định), vùng con dấu/vẽ tay vẫn tối trong mờ + nhãn Con dấu, chữ ký (không thuộc 5 preset; nhận ra bằng trong mờ + nhãn + chấm `SEAL_COLOR` ở danh sách), fake undo vẫn là stub sẵn có của preview.
- Kiểm tra: `cargo test -p engine` xanh toàn bộ (33 suites, `color` 13 test); `cargo check -p hoso-app`, `tsc`, `vite build` đạt; render tĩnh xác nhận đủ 5 nút màu, Vàng đang chọn, chip và ô đúng màu.
- 2026-12-15, rà soát tiêu chí: 13 test `color` (mặc định mọi Nhãn che, đổi màu + undo, gộp/tách màu, JSON cũ còn nguyên Thực thể/Vai trò/Lần nhắc/Người chờ, hex + tương phản WCAG ≥ 4.5:1, mô phỏng mù màu Machado + ΔE, palette TS khớp engine, xuất đúng pixel + chữ đen/trắng mọi preset, xám/đen-trắng phủ kín, fingerprint cũ tương thích) đều xanh; `PageCanvas` giữ màu preset + viền đứt hổ phách + "?" cho ô Chưa chắc, vùng con dấu/vẽ tay vẫn tối trong mờ kèm nhãn riêng; hồ sơ cũ tự nâng cấp vân tay xuất khi mở; `cargo test`, `cargo check`, `tsc`, `vite build` đạt.
