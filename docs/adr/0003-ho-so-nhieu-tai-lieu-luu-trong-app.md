# Hồ sơ nhiều Tài liệu dùng chung Thực thể, lưu trong app, không mã hoá

Ngày 2026-11-22 ta bỏ Hồ sơ nhiều Tài liệu (mỗi Tài liệu độc lập, không lưu file công việc). Ngày 2026-12-11 đảo lại: các giấy tờ của một vụ án (cáo trạng, bản án…) nhắc cùng những người, nên một Hồ sơ gồm nhiều Tài liệu dùng chung Thực thể và Tên nhãn. Cùng một người mang cùng Tên nhãn trên mọi Bản đã che, và duyệt xong Tài liệu này thì Tài liệu kia đã được che sẵn. Hồ sơ lưu trong một file SQLite ở thư mục dữ liệu của app, không xuất file Hồ sơ riêng: kèm bản sao PDF gốc và kết quả OCR, để mở lại làm tiếp mà không cần file gốc hay OCR lại.

## Considered Options

- Chỉ dùng chung Tên nhãn, mỗi Tài liệu giữ Thực thể riêng: bị loại vì sửa, Giữ lại hay gộp ở Tài liệu này không có hiệu lực ở Tài liệu kia.
- File Hồ sơ riêng (`.hoso`) do người dùng chọn chỗ lưu: người dùng không cần mang Hồ sơ sang máy khác, chỉ cần mở lại trên máy mình.
- Mã hoá kho bằng mật khẩu: bị loại vì quên mật khẩu là mất hết Hồ sơ, và tốn công làm. Kho dựa vào mã hoá ổ đĩa của hệ điều hành (FileVault, BitLocker).

## Consequences

- Kho của app kín như chính hồ sơ giấy: bản sao PDF, chữ OCR, Giá trị gốc, tất cả không mã hoá. "Xoá Hồ sơ" phải xoá sạch mọi thứ của Hồ sơ đó.
- Lịch sử Hoàn tác không lưu: mở lại Hồ sơ thì lịch sử trống.
- Che đồng loạt, Xoá hết chỗ che, Cách che Người và Hoàn tác áp cho cả Hồ sơ, không theo từng Tài liệu.
- Dữ liệu chuẩn chỉ dùng được trong Hồ sơ có đúng một Tài liệu, vì khi đánh dấu thì không được Che đồng loạt.
