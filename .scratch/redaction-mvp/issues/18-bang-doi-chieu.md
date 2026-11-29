# 18: Bảng đối chiếu

**What to build:** Mục "Xuất bảng đối chiếu…" (menu ⋯ của thanh công cụ) xuất Bảng đối chiếu của Tài liệu đang xem ra file `.xlsx`, `.csv` hoặc `.txt` (chọn theo đuôi file trong hộp lưu; CSV có BOM UTF-8 để Excel đọc đúng tiếng Việt; TXT mỗi Thực thể một dòng). "Xuất tất cả…" xuất kèm bảng của từng Tài liệu cạnh Bản đã che khi bật trong Cài đặt (mặc định tắt). Bảng đối chiếu không bao giờ nhúng vào Bản đã che.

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
