# 30: Engine: Hồ sơ nhiều Tài liệu dùng chung Thực thể

**What to build:** Hiện mỗi Hồ sơ chỉ chứa văn bản OCR của một Tài liệu. Bản án và cáo trạng của cùng một vụ án thì nhắc cùng những người, nên người dùng phải duyệt lại từ đầu ở từng Tài liệu, và cùng một người có thể mang Tên nhãn khác nhau ở hai Bản đã che. Ticket này cho một Hồ sơ chứa nhiều Tài liệu dùng chung Thực thể và Tên nhãn: che một người ở Tài liệu này thì người đó được Che đồng loạt ở mọi Tài liệu, với cùng một Tên nhãn (ADR-0003). Chỉ làm phần engine; lưu trữ ở ticket 31, giao diện ở ticket 32.

**Blocked by:** (không)

**Status:** chưa làm

Hồ sơ và Tài liệu:
- [ ] Hồ sơ giữ danh sách Tài liệu theo thứ tự thêm vào. Mỗi Lần nhắc, Vùng che vẽ tay, Vùng che con dấu, chỗ đã xoá và chỗ Chưa chắc biết mình thuộc Tài liệu nào
- [ ] Thêm một Tài liệu đã OCR xong: mọi Thực thể đang có được Che đồng loạt vào Tài liệu đó; Thực thể cũ giữ nguyên Tên nhãn
- [ ] Gỡ Tài liệu: bỏ mọi Lần nhắc, Vùng che, chỗ đã xoá, chỗ Chưa chắc của nó; Thực thể không còn Lần nhắc ở Tài liệu nào thì mất theo. Không phải bước Hoàn tác (lịch sử Hoàn tác bị xoá)

Che đồng loạt và Đề xuất:
- [ ] Thực thể mới, ở bất kỳ Tài liệu nào, được Che đồng loạt vào mọi Tài liệu của Hồ sơ (trừ khi đang đánh dấu Dữ liệu chuẩn)
- [ ] Đề xuất chạy trên một Tài liệu; Thực thể Đề xuất ra vẫn được Che đồng loạt sang các Tài liệu khác
- [ ] Tên gọi: xét những Người có họ tên trong cùng Tài liệu với Lần nhắc; Tài liệu đó không có ai mang Tên gọi này thì xét cả Hồ sơ. Đúng một người thì gán, nhiều người thì Chưa chắc. Các lựa chọn của chỗ Chưa chắc theo cùng luật

Tên nhãn và Bảng đối chiếu:
- [ ] Đánh số Tên nhãn (và chữ cái khi Che Tên gọi, Khu vực, Tổ chức) theo thứ tự Tài liệu thêm vào, rồi theo vị trí trong Tài liệu; thứ tự xuất hiện trong danh sách Thực thể cũng vậy
- [ ] Một Bảng đối chiếu cho cả Hồ sơ, thêm cột Tài liệu: tên các Tài liệu nhắc tới Thực thể đó

Thao tác trên cả Hồ sơ:
- [ ] Xoá hết chỗ che đưa cả Hồ sơ, mọi Tài liệu, về như lúc vừa OCR xong
- [ ] Cách che Người chọn một lần cho cả Hồ sơ
- [ ] Hoàn tác, Làm lại: một lịch sử chung cho cả Hồ sơ; mỗi bước cho biết Tài liệu nào bị đổi, để giao diện chuyển sang tab đó

Xuất:
- [ ] Bản đã che của một Tài liệu chỉ dùng Vùng che và lớp chữ của Tài liệu đó, với Tên nhãn chung của Hồ sơ; kiểm tra Rò rỉ theo từng Tài liệu
- [ ] Engine cho biết Bản đã che của một Tài liệu có khác lần xuất trước không (Vùng che, Tên nhãn, lớp chữ), để ticket 31, 32 báo "Đã sửa sau lần xuất", kể cả khi thay đổi đến từ Tài liệu khác

Dữ liệu chuẩn:
- [ ] Đánh dấu, mở, lưu Dữ liệu chuẩn chỉ dùng được khi Hồ sơ có đúng một Tài liệu; Hồ sơ nhiều Tài liệu thì báo lỗi rõ ràng. Bộ đo trong `cli` vẫn chạy với Hồ sơ một Tài liệu

Kiểm tra:
- [ ] Test ở engine: thêm Tài liệu thì Che đồng loạt vào nó mà không đổi Tên nhãn cũ; Thực thể mới ở Tài liệu 2 che cả Tài liệu 1; Tên gọi ưu tiên cùng Tài liệu (Nguyễn Văn Hùng ở cáo trạng, Trần Mạnh Hùng ở bản án, "bị cáo Hùng" ở bản án không Chưa chắc) và rơi về cả Hồ sơ; đánh số theo thứ tự Tài liệu; Gỡ Tài liệu bỏ Thực thể rỗng và đánh số lại; Xoá hết chỗ che cả Hồ sơ; Bảng đối chiếu có cột Tài liệu; Hoàn tác chung báo đúng Tài liệu; Bản đã che mỗi Tài liệu chỉ có Vùng che của nó; Dữ liệu chuẩn từ chối Hồ sơ nhiều Tài liệu
- [ ] Mọi test hiện có (Hồ sơ một Tài liệu) vẫn qua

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
