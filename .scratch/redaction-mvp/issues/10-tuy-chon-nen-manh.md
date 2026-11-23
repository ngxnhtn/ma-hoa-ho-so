# 10: Tuỳ chọn "nén mạnh" cho Bản đã che

**What to build:** Khi xuất, người dùng chọn được "nén mạnh": ảnh trang được chuyển sang ảnh xám, giữ độ phân giải gốc, để Bản đã che nhẹ hơn nhiều. Bản gốc từ máy scan Canon dùng nén nhiều lớp (MRC) nên khoảng 0,6MB/Tài liệu; Bản đã che màu hiện khoảng 8MB/Tài liệu (~1MB/trang). Mặc định vẫn giữ màu để dấu đỏ còn rõ. Lựa chọn có ở cả màn hình xuất và `cli redact`.

**Blocked by:** 09. Theo quyết định của người dùng, làm sau cùng; về kỹ thuật chỉ cần 01.

**Status:** in-progress

- [x] Có tuỳ chọn "nén mạnh" khi xuất trong app và cờ tương ứng trong `cli redact` (thành Mẫu xuất trong Cài đặt; `--color`, `--dpi`, `--quality`)
- [x] Bản đã che nén mạnh nhẹ hơn rõ rệt so với bản màu trên 6 file mẫu; ghi lại số đo vào ticket
- [x] Vùng che vẫn tô đặc (mọi pixel bên trong đều tối) ở cả hai chế độ (mọi kiểu màu, cả 75dpi, JPEG 50)
- [x] Đề xuất có nên nén thêm cho bản màu hay không (chất lượng JPEG, ảnh nền độ phân giải thấp hơn), kèm số đo
- [x] Độ phân giải gốc tính đúng cả khi ảnh scan được đặt xoay 90° trong PDF; trang không có ảnh nào thì dùng mặc định 300dpi (để lại từ review ticket 01, chuyển từ ticket 07 đã bỏ)

## Comments

- 2026-11-23, trước khi làm, đo trên 6 file mẫu (44 trang, tổng kích thước ảnh JPEG, chưa tính lớp chữ): chỉ chuyển sang ảnh xám, giữ độ phân giải gốc và JPEG 85, thì nhẹ hơn 13% (46,6 → 40,6 MB), không phải "nhẹ hơn nhiều" như giả định ban đầu. Dung lượng nằm ở nét chữ sắc ở 300dpi (94% pixel đã gần trắng; đẩy nền thành trắng hẳn không giảm gì), không ở màu.

  | Cách | Tổng 6 file | So với màu hiện nay |
  |---|---|---|
  | Màu, gốc, JPEG 85 (hiện nay) | 46,6 MB | |
  | Màu, gốc, JPEG 75 / 60 | 39,4 / 33,3 MB | −16% / −28% |
  | Màu, 200dpi / 150dpi, JPEG 85 | 24,7 / 16,4 MB | −47% / −65% |
  | Xám, gốc, JPEG 85 / 75 / 60 | 40,6 / 33,5 / 27,6 MB | −13% / −28% / −41% |
  | Xám, 200dpi, JPEG 85 / 75 | 21,9 / 17,6 MB | −53% / −62% |
  | Xám, 150dpi, JPEG 85 | 14,8 MB | −68% |
  | Đen trắng 1-bit, gốc (ước lượng PNG) | ≤ 6,4 MB | ≥ −86% |
  | Bản gốc MRC | 3,3 MB | |
- 2026-11-23, quyết định của người dùng: không chỉ một nút "nén mạnh" mà nhiều lựa chọn. Kiểu màu Màu / Xám / Đen trắng (1-bit), độ phân giải Gốc / 300 / 200 / 150 / 100 / 75dpi (không bao giờ phóng to quá gốc), chất lượng JPEG 95 / 85 / 75 / 60 / 50. Cài đặt có các mẫu xuất: **Giữ nguyên** (mặc định: màu, gốc, JPEG 85), **Cân bằng** (xám, 200dpi, JPEG 75), **Nhẹ nhất** (đen trắng, 300dpi), và **Tuỳ chỉnh** (chọn từng thứ, nhớ trên máy). Áp cho cả Xuất từng tab và Xuất tất cả (app không có màn hình xuất riêng, nút Xuất mở thẳng hộp lưu file). `cli redact` có cờ `--color`, `--dpi`, `--quality`.
- Seam test đã thống nhất: `Engine` xuất với tuỳ chọn (kiểu ảnh, giới hạn độ phân giải, Vùng che tô đặc ở mọi kiểu, chất lượng thấp thì nhỏ hơn); độ phân giải gốc khi nạp (ảnh xoay 90°, trang không có ảnh); cờ của `hoso redact`. Giao diện kiểm tra tay.
- Cách làm: `ExportOptions` (kiểu màu, độ phân giải tối đa, chất lượng JPEG) truyền vào `Engine::redact_with_options`; `Engine::redact` giữ mặc định Giữ nguyên. Độ phân giải xuất = min(gốc, tối đa, 600). Ảnh được tô Vùng che và vẽ Nhãn ở độ phân giải xuất rồi mới đổi sang xám hoặc 1-bit (ngưỡng độ sáng 160), nên Vùng che không bao giờ sáng lên. Đen trắng là ảnh 1-bit `DeviceGray` nén Flate (`miniz_oxide`, MIT/Zlib/Apache). Độ phân giải gốc đo theo ma trận của ảnh (độ dài trục ngang), không theo khung bao, nên đúng khi ảnh đặt xoay. App: Mẫu xuất ở mục "Bản đã che" trong Cài đặt (`exportPresets.ts`, lưu localStorage); chú thích nút Xuất và Xuất tất cả ghi Mẫu đang dùng.
- Thêm ngoài ticket: font Noto Sans (631 KB) và lớp chữ trước đây ghi không nén vào mọi Bản đã che; giờ nén Flate (font còn 321 KB). Bớt ~0,5 MB/Tài liệu ở mọi Mẫu xuất, riêng Nhẹ nhất là −31%.
- Số đo cuối (6 file mẫu, 44 trang, có lớp chữ như app xuất, không Thực thể):

  | Mẫu xuất | Tổng | Mỗi Tài liệu | Mỗi trang | Trước khi nén lớp chữ |
  |---|---|---|---|---|
  | Giữ nguyên (màu, gốc, JPEG 85) | 48,96 MB | ~8,2 MB | 1,11 MB | 52,11 MB |
  | Cân bằng (xám, 200dpi, JPEG 75) | 19,98 MB | ~3,3 MB | 0,45 MB | 23,13 MB |
  | Nhẹ nhất (đen trắng, 300dpi) | 6,95 MB | ~1,16 MB | 0,16 MB | 10,10 MB |
  | Bản gốc MRC | 3,30 MB | ~0,55 MB | | |
- Đề xuất cho bản màu: giữ mặc định màu, độ phân giải gốc, JPEG 85 để dấu đỏ và chữ ký rõ. Hạ JPEG chỉ bớt ít (75: −16%, 60: −28%) mà lấm tấm quanh nét chữ; hạ độ phân giải bớt nhiều hơn (200dpi: −47%, 150dpi: −65%), ai cần màu mà nhẹ thì chọn Tuỳ chỉnh "Màu, 200 dpi". Không đổi mặc định.
- Để sau:
  - Chỉ nhúng các chữ của font thực sự dùng (subset): bớt thêm ~0,3 MB/Tài liệu (đáng kể với Nhẹ nhất, ~28%); cần thêm thư viện subset font, kiểm tra giấy phép theo ADR-0002.
  - Đen trắng có thể nhẹ thêm nhiều lần với CCITT G4 thay Flate (như lớp mask của bản gốc); cần thư viện mã hoá G4.
  - Ngưỡng đen trắng cố định 160; chưa có ngưỡng tự động theo trang.
- Kiểm tra tay còn lại: trong app thật, xuất một Tài liệu bằng mỗi Mẫu xuất, mở xem chữ, dấu mộc, Nhãn (nhất là Nhẹ nhất). Đã có: `cargo check -p hoso-app` qua; giao diện Cài đặt đã xem trên bản xem trước (dữ liệu giả).
- Sửa theo review (Standards, Spec):
  - `Engine::redact_with_progress` đổi tên thành `Engine::redact_with_options` (đường duy nhất để truyền Mẫu xuất).
  - Mục Tuỳ chỉnh và quy tắc "Đen trắng không dùng JPEG" mỗi thứ chỉ còn một chỗ (`exportPresets.ts`).
  - Cài đặt đã lưu: mẫu và giá trị Tuỳ chỉnh kiểm tra riêng; Tuỳ chỉnh hỏng không làm mất mẫu đang chọn.
  - GLOSSARY: Mẫu xuất ứng với `ExportChoice` của app, engine nhận `ExportOptions`; ADR-0001 dùng "Tài liệu mẫu" thay "file mẫu".
- Cố ý giữ:
  - Nén lớp chữ và font là thêm ngoài ticket (đã ghi ở trên), có test.
  - `hoso redact` nhận `--dpi` 50–600 và `--quality` 1–100 bất kỳ, rộng hơn các lựa chọn trong app (CLI dùng để đo); `--quality` không có tác dụng với `--color bw` (đã ghi trong trợ giúp).
  - Engine không kiểm tra `max_dpi` bằng 0, âm: app và CLI đều đã giới hạn.
  - Hàm dựng PDF trong test (`images()`, `single_page_pdf`) chưa gom vào `common/`.
