# 28: Chọn nhiều Thực thể để làm cùng lúc

**What to build:** Chọn nhiều dòng trong danh sách Thực thể (⇧/⌘ bấm, hoặc ô chọn) rồi Giữ lại, đổi Nhãn che, Xoá hay Gộp chúng một lần. Mỗi thao tác là một bước Hoàn tác, nên engine cần lệnh làm trên nhiều Thực thể cùng lúc.

**Blocked by:** 27

**Status:** done

- [x] Chọn nhiều dòng; thanh thao tác hiện số đã chọn
- [x] Giữ lại / Che lại, đổi Nhãn che, Xoá, Gộp vào một Thực thể: mỗi thao tác là một bước Hoàn tác
- [x] Test ở engine cho từng lệnh nhiều Thực thể

## Comments

- 2026-12-16, xong ticket 28: engine `set_kept_many`, `remove_entities`, `set_entity_type_many`, `merge_many` (validate trước bằng `unique_valid_ids`, dedupe id, id lạ không đổi gì; gộp chặn khác trạng thái Giữ lại bằng `Error::MixedKept`); Tauri 4 lệnh `set_kept_many`, `set_entity_type_many`, `remove_entities`, `merge_entities_many` qua `change_case` (mỗi lệnh một bước Hoàn tác); frontend `EntityPanel` checkbox từng dòng + ⇧ bấm chọn dải (cả trên checkbox) + ⌘/Ctrl bấm chọn thêm, thanh `bulk-bar` "Đã chọn N" với Giữ lại/Che lại/đổi Nhãn che/Gộp vào (đích trong nhóm chọn hoặc Thực thể khác cùng Nhãn che + cùng trạng thái)/Xoá/Bỏ chọn; lựa chọn tự bỏ khi dòng bị ẩn/xoá; chỉ bỏ chọn khi thao tác thành công; tooltip phím theo nền tảng (`platform.ts`); `EntityDetail` chỉ gộp cùng Nhãn che + cùng trạng thái; preview `fakeBackend` mô phỏng giữ/xoá/đổi Nhãn che (nhãn mới không trùng)/gộp (dồn Lần nhắc về đích).
- Review 2 trục: Standards phát hiện rủi ro rò rỉ khi gộp Thực thể Giữ lại với Thực thể đang che (Lần nhắc nguồn hết che) → đã chặn ở engine (`MixedKept`) + UI + test cho cả `merge` và `merge_many`; sửa CSS dòng Chưa chắc đang chọn, memo `pool`, error không bỏ chọn, preview nhãn/màu. Spec: thêm ⇧ trên checkbox, chọn đích ngoài nhóm chọn, prune theo dòng đang hiện (`shown`), chặn báo "Hoàn tác" khi đổi Nhãn che không đổi gì, test thêm redo `remove_entities`, xoá `category` khi rời Khác, đích nhận đủ Lần nhắc, thứ tự nhận role/màu, mixed kept không đổi dở. Giữ: validate/dedupe id, nút Bỏ chọn, status sau thao tác, xoá chọn khi đổi lọc (an toàn).
- Kiểm tra: `cargo test -p engine` xanh toàn bộ (34 suites, `bulk` 13 test); `cargo check -p hoso-app`, `tsc`, `vite build` đạt; render tĩnh xác nhận checkbox + aria-label từng dòng.
