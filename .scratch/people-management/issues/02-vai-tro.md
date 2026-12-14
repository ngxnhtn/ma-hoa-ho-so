# 02: Vai trò của Người

**What to build:** Người dùng gán vai trò tố tụng cho từng Người (chọn trong bộ sẵn gồm bị can, bị hại, nhân chứng… hoặc tự thêm vai trò mới) ngay trên dòng thẻ Người lẫn trong màn chi tiết; vai trò theo Hồ sơ khi tắt app mở lại, Hồ sơ cũ mở lên bình thường với vai trò trống. Bảng đối chiếu có thêm cột Vai trò; Bản đã che không lộ vai trò ở bất cứ đâu.

**Blocked by:** 01 (Thẻ Người và nút toolbar).

**Status:** done

## Comments

- 2026-12-14, xong ticket 02: engine `Entity.role` (+`set_role`, rời Person thì mất, gộp giữ đích/trống thì nhận, tách không sao chép, cột Vai trò ở CSV/XLSX/TXT); Tauri `EntityView.role` + lệnh `set_entity_role`; frontend `RoleSelect` + dropdown dưới dòng thẻ Người + mục Vai trò trong chi tiết + `setRole` một bước Hoàn tác; preview giả lập.
- Review 2 trục: 3 lỗi cứng Standards đều sửa (rollback `edit_entity` giữ role, `showRole` + guard đúng Person, fake `clear` xoá roles); Spec thiếu 3 test đã bù (undo, kho reload, plan không lộ vai trò); `set_role` chặn non-Person (`Error::NotPerson`); bỏ preset trùng "Người làm chứng"; tìm được theo vai trò; báo trạng thái cả khi xoá. Giữ: luật gộp/tách (ngữ nghĩa bắt buộc), preset thẩm phán/kiểm sát/luật sư, badge tab, dropdown Che Người, detail chung `focused`, role chữ nguyên văn.
- Kiểm tra: `cargo test -p engine` xanh toàn bộ (31 suites, gồm `role` 10 test + store round-trip); `cargo check -p hoso-app`, `tsc`, `vite build` đạt; render tĩnh RoleSelect/dòng/detail đúng.

- [ ] Dropdown vai trò trên mỗi dòng thẻ Người và trong màn chi tiết, luôn khớp nhau; một lần gán là một bước Hoàn tác
- [ ] Bộ vai trò sẵn dùng được ngay, tự thêm vai trò mới được (kể cả vụ dân sự: nguyên đơn, bị đơn)
- [ ] Tắt app mở lại: vai trò còn nguyên; Hồ sơ lưu từ trước vẫn mở được, vai trò trống, mọi thứ khác nguyên vẹn
- [ ] Bảng đối chiếu xuất ra có cột Vai trò đúng từng người; mở Bản đã che ra soát không thấy vai trò lộ ở ô che, Tên nhãn hay lớp chữ nào
