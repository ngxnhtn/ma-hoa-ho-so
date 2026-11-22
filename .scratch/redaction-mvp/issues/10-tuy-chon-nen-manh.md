# 10: Tuỳ chọn "nén mạnh" cho Bản đã che

**What to build:** Khi xuất, người dùng chọn được "nén mạnh": ảnh trang được chuyển sang ảnh xám, giữ độ phân giải gốc, để Bản đã che nhẹ hơn nhiều. Bản gốc từ máy scan Canon dùng nén nhiều lớp (MRC) nên khoảng 0,6MB/Tài liệu; Bản đã che màu hiện khoảng 8MB/Tài liệu (~1MB/trang). Mặc định vẫn giữ màu để dấu đỏ còn rõ. Lựa chọn có ở cả màn hình xuất và `cli redact`.

**Blocked by:** 09. Theo quyết định của người dùng, làm sau cùng; về kỹ thuật chỉ cần 01.

**Status:** ready-for-agent

- [ ] Có tuỳ chọn "nén mạnh" khi xuất trong app và cờ tương ứng trong `cli redact`
- [ ] Bản đã che nén mạnh nhẹ hơn rõ rệt so với bản màu trên 6 file mẫu; ghi lại số đo vào ticket
- [ ] Vùng che vẫn tô đặc (mọi pixel bên trong đều tối) ở cả hai chế độ
- [ ] Đề xuất có nên nén thêm cho bản màu hay không (chất lượng JPEG, ảnh nền độ phân giải thấp hơn), kèm số đo
- [ ] Độ phân giải gốc tính đúng cả khi ảnh scan được đặt xoay 90° trong PDF; trang không có ảnh nào thì dùng mặc định 300dpi (để lại từ review ticket 01, chuyển từ ticket 07 đã bỏ)
