# Cài đặt Ẩn danh hồ sơ

App chạy **hoàn toàn trên máy**, không cần mạng: PDFium (dựng trang PDF), Tesseract (nhận dạng chữ) và dữ liệu tiếng Việt đã kèm sẵn trong bộ cài, không phải cài thêm gì. App chưa được ký số với Apple hay Microsoft, nên lần mở đầu tiên hệ điều hành sẽ cảnh báo; làm theo các bước dưới đây một lần.

## macOS

Cần máy Mac chip Apple (M1 trở lên) chạy macOS 15 trở lên.

1. Mở file `Ẩn danh hồ sơ_<phiên bản>_aarch64.dmg`, kéo **Ẩn danh hồ sơ** vào thư mục **Applications**.
2. Mở app trong Applications. macOS báo không mở được vì Apple không thể kiểm tra app không có phần mềm độc hại: bấm **Xong** (đừng bấm "Chuyển vào Thùng rác").
3. Mở **Cài đặt hệ thống → Quyền riêng tư & Bảo mật**, kéo xuống mục **Bảo mật**, thấy dòng báo *"Ẩn danh hồ sơ" đã bị chặn*: bấm **Vẫn mở**. macOS hỏi lại: bấm **Vẫn mở** lần nữa, rồi nhập mật khẩu máy (hoặc dùng Touch ID).
4. Từ lần sau app mở bình thường.

Nếu macOS báo app *"bị hỏng và không thể mở"* (thường gặp khi tải về qua trình duyệt), mở **Terminal** và chạy lệnh dưới, rồi mở app lại:

```sh
xattr -dr com.apple.quarantine "/Applications/Ẩn danh hồ sơ.app"
```

Mở app lần đầu mất vài giây (app dựng sẵn hộp chọn file để các lần mở Tài liệu sau hiện ngay).

## Windows

Cần Windows 10 hoặc 11, 64-bit.

1. Mở file `Ẩn danh hồ sơ_<phiên bản>_x64-setup.exe`.
2. Windows báo *"Windows đã bảo vệ máy tính của bạn"* (SmartScreen): bấm **Thông tin thêm**, rồi **Vẫn chạy**.
3. Làm theo trình cài đặt. App được cài cho tài khoản Windows đang dùng, không cần quyền quản trị. Máy chưa có Microsoft WebView2 (Windows 11 và phần lớn máy Windows 10 đã có sẵn) thì bộ cài tự cài kèm từ bản có sẵn trong bộ cài, không tải về; bước này có thể hỏi quyền quản trị.
4. Mở app từ menu Start: **Ẩn danh hồ sơ**.

## Gỡ cài đặt

- macOS: kéo app trong Applications vào Thùng rác.
- Windows: **Cài đặt → Ứng dụng → Ẩn danh hồ sơ → Gỡ cài đặt**.

App không lưu Tài liệu hay dữ liệu nào ngoài Bản đã che (và Dữ liệu chuẩn) do anh/chị tự xuất ra.
