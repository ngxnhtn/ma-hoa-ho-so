# 29: Chỗ chưa chắc: hỏi "là ai?", duyệt lần lượt, hiện rõ trên trang

**What to build:** Một Lần nhắc có thể là của nhiều Thực thể, ví dụ "bị cáo Hùng" khi Hồ sơ có cả Nguyễn Văn Hùng lẫn Trần Mạnh Hùng, hay OCR đọc "Hung" giữa "Hùng" và "Hưng". Phần mềm tạm gán cho Thực thể được nhắc gần nhất phía trước rồi gắn cờ. Người dùng không biết chỗ nào chưa chắc, chỗ đó ở đâu, và phải làm gì: màn hình chỉ có nút "Đúng"; muốn chuyển sang người kia thì phải Tách rồi Gộp; trên trang chỗ chưa chắc trông y hệt chỗ chắc chắn; xuất thì không ai nhắc. Ticket này biến mỗi chỗ chưa chắc thành một câu hỏi rõ ràng, dẫn người dùng đi qua từng câu, và đổi tên cờ "Cần duyệt" thành **Chưa chắc**.

**Blocked by:** 27

**Status:** in-progress

Engine:
- [x] Các lựa chọn của một Lần nhắc Chưa chắc: những Thực thể cùng Nhãn che mà chữ đó có thể là (trùng Tên gọi; khớp nguyên giá trị khi bỏ dấu, chịu lỗi OCR), kể cả Thực thể đang tạm gán
- [x] Chuyển một Lần nhắc sang Thực thể khác: hết Chưa chắc, Tên nhãn đổi theo, Thực thể cũ hết Lần nhắc thì bị bỏ. Một bước Hoàn tác

Câu hỏi:
- [x] Mỗi chỗ Chưa chắc hỏi "“Hùng” ở trang 3 là ai?", kèm ngữ cảnh và các lựa chọn: các Thực thể có thể là (đánh dấu cái đang tạm gán), Người khác (Thực thể mới), Không che chỗ này. Chọn một là một bước Hoàn tác
- [x] Ở màn chi tiết Thực thể, Lần nhắc Chưa chắc hiện ngay câu hỏi đó thay cho nút "Đúng"

Duyệt lần lượt:
- [x] Còn chỗ Chưa chắc thì dải cảnh báo hổ phách "N chỗ chưa chắc là của ai" ngay dưới thanh công cụ, bấm để mở thẻ Chưa chắc ở cột phải (thay thanh báo đầu thẻ Thực thể, 2026-12-14)
- [x] Chế độ hỏi từng câu: trang nhảy tới và tô chỗ đó, phím 1–4 để chọn, chọn xong sang câu sau, "Bỏ qua", tiến độ 1/3; hết thì báo "Đã duyệt xong" rồi về danh sách
- [x] Bỏ chip "Cần duyệt" (thanh báo là lối vào)

Hiện rõ:
- [x] Trên trang: chỗ Chưa chắc là ô hổ phách viền đứt, có dấu "?" ở góc; bấm thì mở câu hỏi của chỗ đó
- [x] Danh sách: dòng Thực thể có chỗ Chưa chắc có vạch hổ phách bên trái và chữ "1 chỗ chưa chắc". Thẻ Chưa chắc có huy hiệu số chỗ; thanh trạng thái ghi "N chỗ chưa chắc"

Xuất:
- [x] Xuất Bản đã che khi còn chỗ Chưa chắc thì hỏi lại: các chỗ này vẫn được che, nhưng có thể sai Tên nhãn; [Duyệt trước] [Vẫn xuất]. Xuất tất cả hỏi một lần, kể tên các Tài liệu còn chỗ Chưa chắc

Tên gọi:
- [x] Đổi "Cần duyệt" thành "Chưa chắc" trong giao diện, chú thích code và `GLOSSARY.md` (_Avoid_: Cần duyệt, dễ lẫn với bước Duyệt)

Kiểm tra:
- [x] Test ở engine: lựa chọn khi trùng Tên gọi và khi OCR đọc lệch dấu; chuyển Lần nhắc (hết Chưa chắc, Tên nhãn, bỏ Thực thể rỗng, một bước Hoàn tác)
- [ ] Soát trên bản preview, rồi người dùng kiểm tra tay trong app thật

## Comments

- 2026-12-11, quyết định khi đặt ticket (grill với người dùng): hỏi "là ai?" thay cho nút "Đúng"; thanh báo và chế độ duyệt từng câu là lối vào chính, bỏ chip Cần duyệt; chỗ Chưa chắc vẽ khác hẳn trên trang; hỏi lại khi xuất (không chặn hẳn: các chỗ này vẫn được che, chỉ có thể sai Tên nhãn); đổi tên cờ thành Chưa chắc; Thực thể do Đề xuất tạo (✨) không vào hàng câu hỏi.
- 2026-12-11, cách làm:
  - Engine: `Case::possible_owners(at)` tính lúc dựng màn Duyệt, không lưu lúc gắn cờ, để không cũ khi Thực thể bị xoá, gộp: cùng Nhãn che, và (Lần nhắc là một chữ) Người mang Tên gọi đó, hoặc Thực thể có chỗ khớp nguyên giá trị trùng đúng chỗ đó (cùng cách khớp với Che đồng loạt, nay tách ra `value_hits`). Lần nhắc chắc chắn: rỗng. Gửi lên qua `MentionView.possible_owners`.
  - `Case::move_mention(at, to)`: xác nhận (hết Chưa chắc, Che đồng loạt không gắn lại) rồi chuyển nếu `to` khác Thực thể đang giữ; Thực thể cũ rỗng thì bỏ. `mark_reviewed` nay là `move_mention` về chính nó. Lệnh Tauri `mark_reviewed` thay bằng `move_mention`.
  - Câu trả lời: Thực thể có sẵn → `move_mention`; Người khác → tách Lần nhắc đó (`split_entity`, đã có); Không che → `remove_mention`. Thanh trạng thái báo "“Hùng” ở trang 3: Trần Mạnh Hùng (⌘Z để Hoàn tác)".
  - Giao diện: `uncertain.ts` (danh sách chỗ Chưa chắc, xếp theo vị trí Vùng che trên trang), `UncertainReview.tsx` (thanh báo, câu hỏi, chế độ hỏi lần lượt), `LabelChip.tsx` tách ra để dùng chung. Chế độ hỏi ghi "còn N chỗ" (danh sách ngắn lại sau mỗi câu trả lời, nên không ghi 1/4), thanh tiến độ tính từ lúc bắt đầu; "Bỏ qua" sang câu sau, hết câu mà còn chỗ bỏ qua thì mời "Duyệt lại từ đầu". Phím 1–9 chỉ ở tab đang xem, không khi đang gõ chữ; Esc thoát.
  - Bấm một ô trên trang: chỗ Chưa chắc thì mở câu hỏi của nó, chỗ khác thì mở màn chi tiết (thay hiệu ứng "chọn Lần nhắc thì mở chi tiết" của ticket 27 bằng một hàm cho cú bấm trên trang, để bấm Lần nhắc trong màn chi tiết không kéo sang chế độ hỏi).
  - Trên trang: nền hổ phách, viền đứt, chấm "?" ở góc phải trên. Thanh trạng thái "⚠ N chỗ chưa chắc" bấm được để bắt đầu hỏi.
  - Xuất: hỏi bằng `ask` [Vẫn xuất] / [Duyệt trước] (Duyệt trước mở chế độ hỏi). Xuất tất cả hỏi trước khi chọn thư mục, [Vẫn xuất] / [Huỷ], kể tên Tài liệu kèm số chỗ.
  - Đổi "Cần duyệt" → "Chưa chắc" trong chú thích engine, test, Tauri và `GLOSSARY.md` (định nghĩa mới nói rõ chỗ đó vẫn bị che, chỉ có thể sai Tên nhãn; Duyệt gồm cả chọn Thực thể cho chỗ Chưa chắc). Tên trong code (`needs_review`) giữ nguyên.
  - Test: `engine/tests/uncertain.rs` (lựa chọn khi trùng Tên gọi, khi OCR lệch dấu; chắc chắn thì không có lựa chọn; chuyển sang người kia: hết Chưa chắc kể cả Che đồng loạt lại, mang Tên nhãn người được chọn; chọn đúng người đang giữ; Thực thể rỗng bị bỏ; Thực thể lạ hay chỉ số sai thì không đổi gì), `review.rs` (chuyển là một bước Hoàn tác, Làm lại). Đã thử bỏ từng điều kiện (luật Tên gọi, luật nguyên giá trị, xác nhận, bỏ Thực thể rỗng): mỗi cái đều có test hỏng.
  - Preview: thêm "Lê Văn Bình", nên 4 chữ "Bình" đứng riêng là chỗ Chưa chắc; bản xem thử chuyển, bỏ, tách được các chỗ này.
  - Đã soát trên preview: thanh báo, vạch ở dòng, huy hiệu tab, thanh trạng thái, ô "?" trên trang; "Duyệt 4 chỗ" → phím 2 chuyển sang Lê Văn Bình (ô thành "Người #7"), tự sang câu sau, trang nhảy theo; hết câu thì "Đã duyệt xong"; bấm ô "?" mở đúng câu hỏi; màn chi tiết hiện câu hỏi dưới mỗi Lần nhắc Chưa chắc.
  - Sửa khi soát: lớp `.review` của chế độ hỏi trùng `.mention-item.review` làm vỡ hàng Lần nhắc; đổi thành `.review-mode` và `.mention-item.uncertain`.
- 2026-12-14, dời lối vào duyệt khỏi đầu thẻ Thực thể: dải cảnh báo ngay dưới thanh công cụ (cả dải là một nút) mở thẻ Chưa chắc riêng ở cột phải (Thực thể | Người | Chưa chắc | Tìm để che), duyệt từng câu ngay trong cột, trang nhảy theo câu hỏi mà không che văn bản. Thẻ Chưa chắc chữ hổ phách đậm kèm huy hiệu số chỗ; bấm ô "?" trên trang, nút ở thanh trạng thái hay "Duyệt trước" khi xuất đều mở đúng câu. `Dialog` thêm `className` và `footer` tuỳ chọn (giữ cho Đề xuất che, Cài đặt). Kiểm tra: `pnpm build` đạt; render tĩnh ribbon và wizard với dữ liệu giả cho markup đúng.
- Chưa thử được trên preview: nút "Duyệt trước" khi xuất (hộp hỏi giả của preview luôn trả lời nút đồng ý).
