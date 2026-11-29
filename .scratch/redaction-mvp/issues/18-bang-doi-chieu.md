# 18: Bảng đối chiếu

**What to build:** Các mục "Xuất Bảng đối chiếu ra Excel / CSV / Văn bản…" (menu ⋯ của thanh công cụ) xuất Bảng đối chiếu của Tài liệu đang xem ra file `.xlsx`, `.csv` hoặc `.txt` (chọn theo đuôi file trong hộp lưu; CSV có BOM UTF-8 để Excel đọc đúng tiếng Việt; TXT mỗi Thực thể một dòng). "Xuất tất cả…" xuất kèm bảng của từng Tài liệu cạnh Bản đã che khi bật trong Cài đặt (mặc định tắt). Bảng đối chiếu không bao giờ nhúng vào Bản đã che.

**Blocked by:** 06

**Status:** in-progress

- [x] Cột: Nhãn, Loại, Tên loại, Giá trị gốc, Giữ lại, Số Lần nhắc; thứ tự như danh sách Thực thể
- [x] Thực thể Giữ lại vẫn có dòng, cột Nhãn để trống
- [x] File XLSX, CSV và TXT mở được (Excel, trình soạn thảo) với đúng chữ tiếng Việt (test: XLSX đọc lại bằng `calamine`; mở bằng Excel thật cần kiểm tra tay)
- [x] Kiểm tra rò rỉ: Bản đã che xuất cùng lúc không chứa giá trị gốc nào từ bảng

## Comments

- 2026-11-22: người dùng quyết định bỏ ticket này: không xuất Bảng đối chiếu. Bảng chứa toàn bộ Giá trị gốc dạng chữ thường, không cần thì không tạo ra cho an toàn.
- 2026-11-29: người dùng mở lại ticket, thêm định dạng TXT. Quyết định: "Xuất tất cả" kèm Bảng đối chiếu là tùy chọn trong Cài đặt (Không / XLSX / CSV / TXT), mặc định Không, vì bảng chứa Giá trị gốc dạng chữ; TXT mỗi Thực thể một dòng ("Người #1: Nguyễn Văn A (Người, 5 Lần nhắc)", Giữ lại thì "(Giữ lại) …"). Seam test: engine tạo bảng từ Hồ sơ và ghi ra ba định dạng (XLSX đọc lại bằng `calamine`); xuất Bản đã che cùng Hồ sơ thì lớp chữ không chứa Giá trị gốc nào của bảng. Giao diện kiểm tra tay.
- XLSX: `rust_xlsxwriter` (MIT hoặc Apache-2.0); đọc lại trong test bằng `calamine` (MIT, chỉ dev). Cây phụ thuộc của engine không có giấy phép copyleft (ADR-0002).
- Cách làm: `Case::reference_table` (module `engine/src/reference_table.rs`) dựng bảng từ danh sách Thực thể; `ReferenceTable::encode(TableFormat)` ghi XLSX (một trang "Bảng đối chiếu", tiêu đề in đậm cố định khi cuộn, số Lần nhắc là số), CSV (BOM UTF-8, CRLF, ô có dấu phẩy, ngoặc kép trong ngoặc kép), TXT (CRLF). Định dạng theo đuôi file (`TableFormat::from_path`); tên mặc định `<tên gốc>_doi-chieu.<đuôi>` cạnh Tài liệu. App: mục "Xuất bảng đối chiếu…" đầu menu ⋯ (hộp lưu có ba loại file, mặc định .xlsx); Cài đặt "Xuất tất cả kèm Bảng đối chiếu: Không / Excel / CSV / Văn bản" (lưu trên máy, mặc định Không); Xuất tất cả hỏi trước khi ghi đè cả bảng trùng tên và báo số bảng đã xuất kèm. Bản xem trước: đã xem menu, Cài đặt, thông báo Xuất tất cả.
- Kiểm tra tay còn lại: trong app thật, xuất bảng một Tài liệu ra cả ba định dạng, mở bằng Excel (Windows, macOS) và Notepad/TextEdit.
- Sửa theo review (Standards, Spec, rà bảo mật tự động):
  - CSV: ô mở đầu bằng "=", "+", "-", "@", tab, CR thêm dấu "'" để Excel không chạy như công thức (chữ OCR là dữ liệu từ bên ngoài, ví dụ "=HYPERLINK(…)"); XLSX vốn ghi mọi ô kiểu chữ. Rà bảo mật lần hai: Excel đặt khu vực Việt Nam tách cột bằng ";" và không biết ngoặc kép giữa ô, nên ký tự công thức ngay sau ";" hay xuống dòng trong giá trị cũng thêm "'"; ô có ";" nằm trong ngoặc kép. Không dùng dòng `sep=,` vì Excel bỏ qua BOM khi có nó (hỏng chữ tiếng Việt).
  - Mỗi định dạng một mục trong menu ⋯ (hộp lưu của macOS không có chỗ chọn loại file); tên mặc định theo định dạng.
  - Test Rò rỉ chạy cả Che cả họ tên và Che Tên gọi (mặc định của app), kiểm tra cả Giá trị gốc trọn vẹn, và không qua suông khi bảng rỗng.
  - Một danh sách định dạng (TS `TABLE_FORMATS`, Rust `TableFormat::ALL`); `Case::reference_table` về `case.rs` cạnh `ground_truth`; cột số Lần nhắc tách khỏi các cột chữ; "Giá trị gốc" thay "thông tin thật".
- Cố ý giữ:
  - CSV dấu phẩy (chuẩn RFC 4180). Excel đặt khu vực Việt Nam dùng ";" nên có thể dồn cả dòng vào một cột, và Excel tự đoán kiểu nên bỏ số 0 đầu số giấy tờ, điện thoại: menu và Cài đặt ghi rõ dùng Excel thì chọn XLSX.
  - TXT có dòng đầu "Bảng đối chiếu: <tên Tài liệu>" và Loại Khác ghi "(Khác: <Tên loại>, …)", thêm vào mẫu đã chốt để biết bảng của Tài liệu nào và Tên loại.
  - Thứ tự theo danh sách Thực thể theo Loại (`Case::entities`); ô "Cần duyệt" ở đầu cột Thực thể trong app chỉ là chỗ soát tạm, không đổi thứ tự trong bảng.
  - "Xuất tất cả" với hai tab trùng tên file: tab sau bị bỏ qua từ bước Bản đã che (như trước), bảng chỉ ghi sau khi Bản đã che của chính tab đó xuất xong.
