# Bản đã che được dựng lại từ ảnh toàn trang, không sửa PDF gốc

File scan từ máy Canon iR-ADV là PDF dạng MRC: mỗi trang là một ảnh nền JPEG cộng nhiều lớp mask chữ CCITT 1-bit chồng lên. Nếu chỉ tô đen ảnh nền hoặc phủ annotation, chữ gốc vẫn còn ở lớp mask. Vì vậy mỗi trang được dựng (rasterize) thành một ảnh duy nhất, tô đặc pixel tại các Vùng che, rồi ghi vào một PDF **mới**. Không sao chép bất kỳ object, metadata hay lớp chữ nào từ file gốc. Lớp chữ tìm kiếm được sinh lại từ OCR, trong đó thông tin bị che đã thay bằng Nhãn.

## Consequences

- Ngoại lệ có chủ ý: Vùng che Con dấu, chữ ký không tô đặc mà tẩy mực đỏ trong vùng thành màu giấy để chữ đen bên dưới vẫn đọc được, không in Tên nhãn (xem `GLOSSARY.md`, spec `.scratch/seal-red-ink/spec.md`).
- Bản đã che thường nặng hơn bản gốc vì mất kiểu nén MRC, và metadata gốc (máy scan, thời điểm scan) bị bỏ, đây là điều cố ý.
- Muốn nhẹ hơn thì chọn Mẫu xuất (ticket 10): ảnh trang vẫn là một ảnh duy nhất, tô đặc trước khi nén, nhưng có thể là ảnh xám, ảnh đen trắng 1-bit hoặc độ phân giải thấp hơn. Trên 6 Tài liệu mẫu: màu ~8,2 MB/Tài liệu, xám 200dpi ~3,3 MB, đen trắng ~1,2 MB, bản gốc MRC ~0,55 MB. Chưa tự dựng lại MRC (lớp chữ 1-bit trên nền màu độ phân giải thấp, nhẹ gần như bản gốc mà giữ dấu đỏ): phải tô Vùng che ở cả hai lớp và tách chữ khỏi dấu mộc cho đúng.
