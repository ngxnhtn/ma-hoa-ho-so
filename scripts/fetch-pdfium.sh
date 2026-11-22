#!/usr/bin/env bash
# Tải PDFium dựng sẵn (bblanchon/pdfium-binaries, BSD/Apache) vào vendor/pdfium.
# Phiên bản chốt cứng và kiểm tra mã băm SHA-256 trước khi giải nén: bộ cài
# phát hành kèm đúng thư viện này. Đổi phiên bản thì cập nhật cả mã băm.
# Chỉ cần mạng ở giai đoạn dev; app khi chạy hoàn toàn offline.
set -euo pipefail
cd "$(dirname "$0")/.."
release="chromium/8165"
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) asset=pdfium-mac-arm64 sha=112e74d717f3e0310273b70f3c8780e8a61ff11b34834124465c8305c841d350 ;;
  MINGW*-x86_64|MSYS*-x86_64) asset=pdfium-win-x64 sha=ca7338ae7779b8b1b82f4580305c4d762d214f8df1d54b47647fe3cc75989ded ;;
  *) echo "Nền tảng chưa hỗ trợ: $(uname -s)-$(uname -m) (chỉ macOS Apple Silicon và Windows x64)" >&2; exit 1 ;;
esac
archive=$(mktemp)
trap 'rm -f "$archive"' EXIT
curl -fsSL -o "$archive" "https://github.com/bblanchon/pdfium-binaries/releases/download/${release/\//%2F}/$asset.tgz"
actual=$( (command -v sha256sum >/dev/null && sha256sum "$archive" || shasum -a 256 "$archive") | cut -d' ' -f1)
[[ "$actual" == "$sha" ]] || { echo "Mã băm PDFium không khớp: $actual (cần $sha)" >&2; exit 1; }
rm -rf vendor/pdfium && mkdir -p vendor/pdfium
tar xzf "$archive" -C vendor/pdfium
echo "PDFium $release ($asset, mã băm khớp) -> vendor/pdfium"
