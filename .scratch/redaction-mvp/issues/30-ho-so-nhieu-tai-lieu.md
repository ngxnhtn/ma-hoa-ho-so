# 30: Engine: Hồ sơ nhiều Tài liệu dùng chung Thực thể

**What to build:** Hiện mỗi Hồ sơ chỉ chứa văn bản OCR của một Tài liệu. Bản án và cáo trạng của cùng một vụ án thì nhắc cùng những người, nên người dùng phải duyệt lại từ đầu ở từng Tài liệu, và cùng một người có thể mang Tên nhãn khác nhau ở hai Bản đã che. Ticket này cho một Hồ sơ chứa nhiều Tài liệu dùng chung Thực thể và Tên nhãn: che một người ở Tài liệu này thì người đó được Che đồng loạt ở mọi Tài liệu, với cùng một Tên nhãn (ADR-0003). Chỉ làm phần engine; lưu trữ ở ticket 31, giao diện ở ticket 32.

**Blocked by:** (không)

**Status:** in-progress (còn kiểm tra tay app một Tài liệu)

Hồ sơ và Tài liệu:
- [x] Hồ sơ giữ danh sách Tài liệu theo thứ tự thêm vào. Mỗi Lần nhắc, Vùng che vẽ tay, Vùng che con dấu, chỗ đã xoá và chỗ Chưa chắc biết mình thuộc Tài liệu nào
- [x] Thêm một Tài liệu đã OCR xong: mọi Thực thể đang có được Che đồng loạt vào Tài liệu đó; Thực thể cũ giữ nguyên Tên nhãn
- [x] Gỡ Tài liệu: bỏ mọi Lần nhắc, Vùng che, chỗ đã xoá, chỗ Chưa chắc của nó; Thực thể không còn Lần nhắc ở Tài liệu nào thì mất theo. Không phải bước Hoàn tác (lịch sử Hoàn tác bị xoá)

Che đồng loạt và Đề xuất:
- [x] Thực thể mới, ở bất kỳ Tài liệu nào, được Che đồng loạt vào mọi Tài liệu của Hồ sơ (trừ khi đang đánh dấu Dữ liệu chuẩn)
- [x] Đề xuất chạy trên một Tài liệu; Thực thể Đề xuất ra vẫn được Che đồng loạt sang các Tài liệu khác
- [x] Tên gọi: xét những Người có họ tên trong cùng Tài liệu với Lần nhắc; Tài liệu đó không có ai mang Tên gọi này thì xét cả Hồ sơ. Đúng một người thì gán, nhiều người thì Chưa chắc. Các lựa chọn của chỗ Chưa chắc theo cùng luật

Tên nhãn và Bảng đối chiếu:
- [x] Đánh số Tên nhãn (và chữ cái khi Che Tên gọi, Khu vực, Tổ chức) theo thứ tự Tài liệu thêm vào, rồi theo vị trí trong Tài liệu; thứ tự xuất hiện trong danh sách Thực thể cũng vậy
- [x] Một Bảng đối chiếu cho cả Hồ sơ, thêm cột Tài liệu: tên các Tài liệu nhắc tới Thực thể đó

Thao tác trên cả Hồ sơ:
- [x] Xoá hết chỗ che đưa cả Hồ sơ, mọi Tài liệu, về như lúc vừa OCR xong
- [x] Cách che Người chọn một lần cho cả Hồ sơ
- [x] Hoàn tác, Làm lại: một lịch sử chung cho cả Hồ sơ; mỗi bước cho biết Tài liệu nào bị đổi, để giao diện chuyển sang tab đó

Xuất:
- [x] Bản đã che của một Tài liệu chỉ dùng Vùng che và lớp chữ của Tài liệu đó, với Tên nhãn chung của Hồ sơ; kiểm tra Rò rỉ theo từng Tài liệu
- [x] Engine cho biết Bản đã che của một Tài liệu có khác lần xuất trước không (Vùng che, Tên nhãn, lớp chữ), để ticket 31, 32 báo "Đã sửa sau lần xuất", kể cả khi thay đổi đến từ Tài liệu khác

Dữ liệu chuẩn:
- [x] Đánh dấu, mở, lưu Dữ liệu chuẩn chỉ dùng được khi Hồ sơ có đúng một Tài liệu; Hồ sơ nhiều Tài liệu thì báo lỗi rõ ràng. Bộ đo trong `cli` vẫn chạy với Hồ sơ một Tài liệu

Kiểm tra:
- [x] Test ở engine: thêm Tài liệu thì Che đồng loạt vào nó mà không đổi Tên nhãn cũ; Thực thể mới ở Tài liệu 2 che cả Tài liệu 1; Tên gọi ưu tiên cùng Tài liệu (Nguyễn Văn Hùng ở cáo trạng, Trần Mạnh Hùng ở bản án, "bị cáo Hùng" ở bản án không Chưa chắc) và rơi về cả Hồ sơ; đánh số theo thứ tự Tài liệu; Gỡ Tài liệu bỏ Thực thể rỗng và đánh số lại; Xoá hết chỗ che cả Hồ sơ; Bảng đối chiếu có cột Tài liệu; Hoàn tác chung báo đúng Tài liệu; Bản đã che mỗi Tài liệu chỉ có Vùng che của nó; Dữ liệu chuẩn từ chối Hồ sơ nhiều Tài liệu
- [x] Mọi test hiện có (Hồ sơ một Tài liệu) vẫn qua
- [ ] Người dùng mở app thật: một Tài liệu vẫn OCR, Đề xuất, Duyệt, Hoàn tác, xuất, Dữ liệu chuẩn như trước (app nay giữ chỗ Tài liệu trong Hồ sơ từ lúc mở)

## Comments

- 2026-12-11, quyết định khi đặt ticket (grill với người dùng, ADR-0003):
  1. Hồ sơ là một nhóm Tài liệu dùng chung Thực thể và Tên nhãn (không chỉ dùng chung Tên nhãn); đảo quyết định ngày 2026-11-22 ở ticket 06.
  2. Che đồng loạt chạy trên cả Hồ sơ, cả khi thêm Tài liệu mới; Đề xuất vẫn chỉ khi bấm, cho Tài liệu đang xem.
  3. Tên gọi: ưu tiên Người trong cùng Tài liệu, không có thì xét cả Hồ sơ.
  4. Đánh số Tên nhãn theo thứ tự thêm Tài liệu rồi vị trí; không đổi thứ tự Tài liệu được, nên thêm Tài liệu mới không đổi số của Thực thể đã có.
  5. Một Bảng đối chiếu cho cả Hồ sơ, có cột Tài liệu.
  6. Gỡ Tài liệu không Hoàn tác được (phải giữ cả bản sao PDF); Thực thể rỗng mất, Tên nhãn có thể đánh lại.
  7. Xoá hết chỗ che, Cách che Người, Hoàn tác áp cho cả Hồ sơ (xoá một Tài liệu thì Che đồng loạt từ Tài liệu khác che lại ngay, nên không có Xoá hết chỗ che cho một Tài liệu).
  8. Dữ liệu chuẩn chỉ dùng cho Hồ sơ một Tài liệu.
- 2026-12-11, cách làm:
  - Hồ sơ nối trang các Tài liệu theo thứ tự thêm vào thành "trang của Hồ sơ" (`case/documents.rs`). Mọi Lần nhắc, Vùng che, vị trí Chưa chắc, chỗ đã xoá tính theo trang của Hồ sơ, nên Che đồng loạt, thứ tự xuất hiện và đánh số Tên nhãn tự chạy trên cả Hồ sơ mà không phải sửa thuật toán. Riêng Kế hoạch xuất của một Tài liệu (`redaction_plan_for`) và văn bản của một Tài liệu (`document_text`) đánh số trang từ 0 như trong file của nó; nơi gọi đổi trang qua `document_pages`.
  - API: `Case::empty`, `add_document(name, text)`, `add_document_awaiting_ocr(name, &[PageInfo])` + `set_document_text(doc, text)` (Tài liệu giữ chỗ trong lúc OCR, để thứ tự là thứ tự thêm vào chứ không phải thứ tự OCR xong; Vùng che vẽ trước khi OCR xong có trang để đứng), `documents`, `document_pages`, `has_text`, `document_text`, `suggest_and_propagate(doc, types)`, `redaction_plan_for(doc, manual)`, `RedactionPlan::fingerprint`, `load_ground_truth`. `Case::new(text)` vẫn là Hồ sơ một Tài liệu (CLI, test).
  - Tìm kiếm (cả Che đồng loạt) không khớp cụm vắt qua hai Tài liệu (`search_parts`).
  - Tên gọi: `named_in_same_document` lọc các Người cùng Tên gọi còn những người được nêu tên trong Tài liệu đó (Lần nhắc từ hai chữ, hay Người chỉ biết Tên gọi có Lần nhắc ở đó); rỗng thì cả Hồ sơ. Dùng cho gán Tên gọi, gắn cờ Chưa chắc và các lựa chọn của chỗ Chưa chắc. Thêm test giữ hành vi cũ: Người người dùng tạo chỉ biết Tên gọi vẫn làm Tên gọi đó Chưa chắc.
  - `ReviewState` luôn có Hồ sơ (bỏ `Option<Case>`, bỏ `start_case`); `Review::new(case)`. Thêm Tài liệu, OCR xong không phải bước Hoàn tác: khi Hoàn tác về trạng thái cũ, trạng thái đó nhận các Tài liệu thêm vào hay OCR xong sau nó rồi Che đồng loạt vào (`catch_up_documents`). `undo`/`redo` trả về các Tài liệu đổi theo (Bản đã che, chỗ Chưa chắc, chỗ Giữ lại khác đi). `Review::remove_document` gỡ cả Vùng che vẽ tay trên trang đó và xoá lịch sử; `Case::remove_document` chỉ dùng trong engine.
  - Bảng đối chiếu: `reference_table(case_name)`, mỗi dòng có các Tài liệu nhắc tới Thực thể; cột "Tài liệu" (CSV, XLSX, TXT) chỉ hiện khi Hồ sơ có từ hai Tài liệu, để Hồ sơ một Tài liệu ra bảng như cũ.
  - Dấu vân tay Bản đã che: FNV-1a 64 bit trên JSON của các Vùng che (xếp theo chỗ, không tính Lần nhắc sở hữu) và lớp chữ; ổn định giữa các lần chạy để ticket 31 lưu.
  - Dữ liệu chuẩn: `ground_truth` trả lỗi, `load_ground_truth` (thay cho thay cả Hồ sơ bằng `from_ground_truth` trong app), bật chế độ đánh dấu và thêm Tài liệu khi đang đánh dấu đều từ chối Hồ sơ nhiều Tài liệu (`Error::GroundTruthNeedsOneDocument`). `Error::NoCase` đổi tên thành `NoOcrText` (Hồ sơ nay luôn có).
  - App (vẫn một Tài liệu mỗi tab): mở tab tạo Hồ sơ một Tài liệu giữ chỗ (Cách che Người theo Cài đặt), OCR xong gọi `set_document_text`; các lệnh cần OCR vẫn báo "chưa có văn bản OCR" như cũ; xuất qua `redaction_plan_for`. CLI: `suggest_and_propagate(doc, …)`.
  - Test: `engine/tests/documents.rs` (25 test) cho từng mục trên; sửa `review.rs`, `reference_table.rs`, `truth.rs`… theo API mới. Đã thử bỏ từng điều kiện chính (không vắt qua hai Tài liệu, Che đồng loạt khi OCR xong, đánh số lại chỗ đã xoá, chỗ Chưa chắc, chỗ đã xác nhận khi Gỡ Tài liệu, Che đồng loạt khi Hoàn tác về trạng thái cũ): mỗi cái đều có test hỏng.
- 2026-12-11, review hai hướng. Đã sửa: dấu vân tay không còn phụ thuộc thứ tự Vùng che; Hoàn tác báo cả Tài liệu chỉ đổi chỗ Chưa chắc, Giữ lại; Gỡ Tài liệu chỉ qua `Review`; cỡ trang dùng `PageInfo`; tách `page_after_removal` dùng chung; đổi tên `named_in_same_document`, `several_documents`, `NoOcrText`; thêm test giữ Tên nhãn cũ với nhiều Thực thể và Tên nhãn chữ cái trùng giữa hai Tài liệu; chữ "Tên nhãn", "Tên gọi" trong chú thích.
- Ghi chú (người dùng nên biết):
  - Thêm Tài liệu có Người (hay Tổ chức) trùng chữ cái với người đã có thì `B` thành `B1`, `B2` (GLOSSARY ghi rõ); dấu "Đã sửa sau lần xuất" sẽ báo Tài liệu đã xuất trước đó.
  - Tài liệu thêm trước mà OCR xong sau Tài liệu thêm sau nó (OCR lỗi rồi chạy lại, mở lại Hồ sơ còn OCR dở) vẫn đứng ở chỗ được thêm, nên số Tên nhãn có thể đổi khi nó OCR xong.
  - Kiểm tra Rò rỉ không cần đổi: nó nhận một Bản đã che và các Giá trị gốc, nên chạy cho từng Tài liệu với Giá trị gốc của cả Hồ sơ.
  - Gỡ Tài liệu không xét lại cờ Chưa chắc ở các Tài liệu còn lại (như khi xoá một Thực thể hiện nay): một Tên gọi có thể còn cờ dù chỉ còn một người mang.
