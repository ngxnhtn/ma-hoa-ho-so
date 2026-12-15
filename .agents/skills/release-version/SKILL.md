---
name: release-version
description: Tạo và phát hành phiên bản mới của app: tạo nhánh release/<YYYY.MM.DD>, ghim version theo ngày dạng yyyy.mm.dd trên nhánh đó, push lên remote và chạy workflow Đóng gói trên GitHub Actions để build bộ cài macOS (.dmg) và Windows (setup.exe). Dùng ngay khi người dùng bảo tạo hoặc phát hành phiên bản mới, lên version, ra bản build, build bộ cài, đóng gói app — kể cả khi chỉ nói "tạo bản mới", "phát hành bản mới", "build bộ cài". TUYỆT ĐỐI KHÔNG tạo GitHub Release hay git tag.
---

# Phát hành phiên bản theo ngày

Khi người dùng bảo tạo hoặc phát hành phiên bản mới, làm ngay theo các bước dưới đây. `main` là nhánh phát triển chính (active dev); mỗi bản phát hành nằm trên nhánh `release/<YYYY.MM.DD>` được ghim version theo ngày, rồi push và build bộ cài bằng GitHub Actions. **Không tạo GitHub Release hay git tag.**

## 1. Chốt version

- Mặc định lấy ngày hôm nay theo giờ máy: `VERSION="$(date +%Y.%m.%d)"`.
- Nếu người dùng đưa version cụ thể (ví dụ `20261216`), chuẩn hoá thành `YYYY.MM.DD` (ví dụ `2026.12.16`). Tauri/Cargo bắt buộc SemVer ba phần nên không dùng `YYYYMMDD` liền.
- Kiểm tra `git status --porcelain`. Nếu có thay đổi chưa commit, dừng lại hỏi người dùng trước (nhánh phát hành không nên mang việc dở).
- Về `main` và cập nhật: `git switch main && git pull --ff-only origin main`.
- Nếu nhánh `release/$VERSION` đã có ở local hoặc remote thì dừng, báo và hỏi người dùng, không ghi đè.

## 2. Tạo nhánh và ghim version

```bash
git switch -c "release/$VERSION"
```

Sửa version ở tất cả các chỗ sau thành `$VERSION`:

- `app/src-tauri/tauri.conf.json` — `"version"` (quyết định version của bộ cài).
- `app/package.json` — `"version"`.
- `app/src-tauri/Cargo.toml` — `version` và dòng phụ thuộc `engine = { version = "...", path = "../../engine" }`.
- `engine/Cargo.toml` — `version`.
- `cli/Cargo.toml` — `version` và dòng phụ thuộc `engine = { version = "...", path = "../engine" }`.

Chạy `cargo check -p hoso-app` để `Cargo.lock` cập nhật theo (và kiểm version hợp lệ). Chạy `pnpm --dir app build` nếu muốn kiểm nhanh frontend trước khi đóng gói.

## 3. Commit và push nhánh

```bash
git add app/package.json app/src-tauri/tauri.conf.json app/src-tauri/Cargo.toml engine/Cargo.toml cli/Cargo.toml Cargo.lock
git commit -m "chore: đặt phiên bản $VERSION theo ngày"
git push -u origin "release/$VERSION"
git switch main
```

Luôn quay working tree về `main` sau khi push; `main` tiếp tục là active dev (version tạm `0.1.0`).

## 4. Build bộ cài trên GitHub

```bash
gh workflow run dong-goi.yml --ref "release/$VERSION"
sleep 3
gh run list --workflow dong-goi.yml --branch "release/$VERSION" --limit 1 --json databaseId,status,conclusion,headSha,url
```

Xác nhận `headSha` của run trùng commit nhánh vừa push, rồi báo URL run cho người dùng. Bộ cài nằm ở mục **Artifacts** của run (`bo-cai-macos` chứa `.dmg`, `bo-cai-windows` chứa `setup.exe`); workflow tự kiểm bộ cài. Nếu có run cũ đang chạy trên cùng nhánh, `concurrency` của workflow sẽ tự huỷ run cũ.

## Không bao giờ

- Không `gh release create`, `gh release upload` hay tạo GitHub Release dưới bất kỳ hình thức nào.
- Không tạo git tag (`v*`) và không đẩy tag để kích hoạt workflow; chỉ dùng `gh workflow run ... --ref "release/$VERSION"`.
- Không force-push hay sửa lịch sử `main`.
