# 06: Nhiều tab và nhập hàng loạt

**What to build:** Người dùng mở nhiều Tài liệu cùng lúc: chọn nhiều PDF trong "Mở Tài liệu…" hoặc kéo thả vào cửa sổ. Mỗi Tài liệu mở thành một tab riêng, độc lập (Thực thể, Nhãn, Vùng che, Duyệt riêng). OCR chạy lần lượt theo hàng đợi theo thứ tự chọn; mỗi tab hiện trạng thái (chờ thứ mấy, đang OCR bao nhiêu trang, xong, lỗi), tab xong trước Duyệt được ngay trong khi tab khác vẫn chạy. "Xuất tất cả…" xuất mọi tab đã OCR xong vào một thư mục. Đóng tab hoặc đóng app khi còn thay đổi chưa xuất thì hỏi lại.

Thay cho ticket 06 cũ (Hồ sơ nhiều Tài liệu, file `.hoso`, Nhãn ghim, sửa Nhãn hàng loạt): người dùng bỏ Hồ sơ nhiều Tài liệu ngày 2026-11-22; Undo/Redo và Bảng đối chiếu tách sang ticket 17, 18; Nhãn ghim và sửa Nhãn hàng loạt bỏ.

**Blocked by:** 02

**Status:** done

- [x] Tài liệu là một kiểu dữ liệu riêng trong engine, thay cho mảng byte PDF đang truyền qua `Engine` và trạng thái Tauri (để lại từ review ticket 01)
- [x] Hàng đợi OCR có test: thứ tự, vị trí chờ, huỷ khi đóng tab, Tài liệu sau tự chạy khi Tài liệu trước xong hoặc lỗi
- [x] Chọn nhiều PDF hoặc kéo thả mở mỗi file một tab, không giành chỗ tab đang xem; mở lại PDF đã có tab thì chuyển sang tab đó
- [x] "Xuất tất cả…" xuất `<tên>_da-che.pdf` cho mọi tab đã OCR xong vào thư mục đã chọn, báo các tab bị bỏ qua, hỏi trước khi ghi đè
- [x] Đóng tab đang chờ hoặc đang OCR thì huỷ việc của tab đó; đóng tab hoặc app khi còn thay đổi chưa xuất thì hỏi lại

## Comments

- 2026-11-22, quyết định của người dùng:
  1. Bỏ Hồ sơ nhiều Tài liệu: mỗi Tài liệu độc lập, không lưu file công việc.
  2. OCR theo hàng đợi, lần lượt từng Tài liệu (OCR một Tài liệu đã dùng hết các nhân); đóng tab thì huỷ việc của tab đó.
  3. Nhập: chọn nhiều file, kéo thả; mỗi file một tab mới, không giành chỗ tab đang xem.
  4. "Xuất Bản đã che…" xuất tab đang xem; "Xuất tất cả…" hỏi thư mục, bỏ qua tab chưa OCR xong và báo lại.
  5. Đóng tab hoặc app khi còn thay đổi chưa xuất thì hỏi lại.
  6. Mở lại PDF đã có tab thì chuyển sang tab đó.
  7. Undo/Redo → ticket 17, Bảng đối chiếu → ticket 18; bỏ Nhãn ghim và sửa Nhãn hàng loạt.
  8. GLOSSARY: Hồ sơ là công việc Duyệt trên một Tài liệu.
  9. Điểm test: Engine nhận kiểu Tài liệu (test có sẵn chuyển sang), hàng đợi OCR.
- 2026-11-22, review hai hướng. Đã sửa:
  - "Xuất tất cả" lấy Vùng che vẽ tay và trạng thái OCR mới nhất lúc xuất từng tab (trước đó dùng bản lúc bấm nút: xuất thiếu Vùng che vừa vẽ mà vẫn coi là đã xuất);
  - đóng tab đang OCR: Tài liệu kế tiếp chỉ chạy khi lượt bị huỷ đã dừng hẳn, hai lượt OCR không chạy chồng;
  - mỗi tab một khoá riêng: Đề xuất, Lan truyền ở tab này không chặn tab khác dựng trang hay lưu kết quả OCR;
  - backend nhận ra Tài liệu đã có tab theo đường dẫn thật, kể cả khi kéo thả trong lúc đang mở; chọn lại Tài liệu đã có tab thì luôn chuyển sang tab đó;
  - macOS: Cmd+Q đi qua bước hỏi lại (mục "Thoát" mặc định thoát thẳng app, không qua sự kiện đóng cửa sổ);
  - lời hỏi khi đóng tab nói rõ "chưa xuất (hay chưa lưu dữ liệu chuẩn)": lưu dữ liệu chuẩn cũng tính là đã lưu, như trước.
- Chưa có test tự động cho phần nối hàng đợi với luồng OCR trong backend Tauri; hàng đợi và việc huỷ OCR của engine có test riêng. Cmd+Q, kéo thả, hỏi khi đóng: kiểm tra tay.
- 2026-12-11: người dùng đảo lại quyết định 1 và 5. Hồ sơ nhiều Tài liệu dùng chung Thực thể, lưu trong app, tự lưu nên không hỏi khi đóng (ADR-0003, ticket 30, 31, 32).
