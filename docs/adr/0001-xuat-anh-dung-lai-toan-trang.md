# Bản đã che được dựng lại từ ảnh toàn trang, không sửa PDF gốc

File scan từ máy Canon iR-ADV là PDF dạng MRC: mỗi trang là một ảnh nền JPEG cộng nhiều lớp mask chữ CCITT 1-bit chồng lên. Nếu chỉ tô đen ảnh nền hoặc phủ annotation, chữ gốc vẫn còn ở lớp mask. Vì vậy mỗi trang được dựng (rasterize) thành một ảnh duy nhất, tô đặc pixel tại các Vùng che, rồi ghi vào một PDF **mới**. Không sao chép bất kỳ object, metadata hay lớp chữ nào từ file gốc. Lớp chữ tìm kiếm được sinh lại từ OCR, trong đó thông tin bị che đã thay bằng Nhãn.

## Consequences

- Bản đã che thường nặng hơn bản gốc vì mất kiểu nén MRC, và metadata gốc (máy scan, thời điểm scan) bị bỏ, đây là điều cố ý.
