# 01: Thẻ Người và nút toolbar

**What to build:** Người dùng mở Hồ sơ, bấm nút "Người" trên toolbar thì cột phải nhảy sang thẻ Người chỉ liệt kê Thực thể mang Nhãn che Tên người, đầy đủ tìm/lọc, màn chi tiết, gộp/tách như thẻ Thực thể. Nút toolbar có huy hiệu đếm số Người. Thẻ Thực thể giữ nguyên, hiện toàn bộ.

**Blocked by:** None (can start immediately).

**Status:** done

- [x] Cột phải có thẻ Người cạnh Thực thể, Chưa chắc, Tìm để che; chỉ hiện Người, đúng số Lần nhắc và huy hiệu Chưa chắc của từng người
- [x] Nút "Người" trên toolbar nhảy sang thẻ Người, huy hiệu đếm khớp số Người trong Hồ sơ (kể cả Hồ sơ nhiều Tài liệu)
- [x] Bấm một người thì màn chi tiết, tô sáng, gộp/tách y như ở thẻ Thực thể
- [x] Hồ sơ không có Người nào thì thẻ hiện trạng thái trống rõ ràng, không lỗi

## Comments

- 2026-12-14, xong ticket 01: `EntityPanel` thêm `typeFilter` + `defaultChip`; `DocumentView` thêm nút toolbar Người, thẻ/tabpanel Người, helper `entityPanel` chung. Review 2 trục: Standards 0 lỗi cứng; Spec phát hiện badge/chip lệch, panel trống mất bộ lọc, mất ngữ cảnh tab — đã sửa hết (thẻ Người mặc định "Cả Hồ sơ", trống vẫn hiện đủ bộ lọc, `revealEntity`/`reviewFrom` giữ ngữ cảnh, gỡ `disabled` nút toolbar). Giữ: badge trên tab (nhất quán 2 thẻ bên), dropdown Che Người ở thẻ Người, detail chung `focused`.
- Kiểm tra: `pnpm typecheck` + `pnpm build` đạt; render tĩnh `EntityPanel` với dữ liệu giả: thẻ Người chỉ hiện Người + chip Cả Hồ sơ + huy hiệu Chưa chắc, thẻ trống hiện "Chưa có Tên người nào." kèm ô lọc, thẻ Thực thể không đổi.
- 2026-12-15, rà soát tiêu chí: `DocumentView` có đủ 4 thẻ; `EntityPanel` lọc `typeFilter="Person"` + `defaultChip="all"`, ẩn Vùng che vẽ tay, `emptyText` báo "Chưa có Tên người nào." kèm nguyên ô lọc/chip; nút toolbar + huy hiệu đếm `personCount` cả Hồ sơ; gộp/tách dùng `pool` và `EntityDetail`; render tĩnh 3 trạng thái (có người / trống / không lọc) đạt; `tsc` + `vite build` đạt. Đã sửa thêm một lỗi xuống dòng ở `openEntity` khi rà soát.
