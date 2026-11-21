#!/usr/bin/env bash
# Tải PDFium dựng sẵn (bblanchon/pdfium-binaries, BSD/Apache) vào vendor/pdfium.
# Chỉ cần mạng ở giai đoạn dev; app khi chạy hoàn toàn offline.
set -euo pipefail
cd "$(dirname "$0")/.."
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) asset=pdfium-mac-arm64 ;;
  Darwin-x86_64) asset=pdfium-mac-x64 ;;
  MINGW*-x86_64|MSYS*-x86_64) asset=pdfium-win-x64 ;;
  *) echo "Nền tảng chưa hỗ trợ: $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac
rm -rf vendor/pdfium && mkdir -p vendor/pdfium
curl -fsSL "https://github.com/bblanchon/pdfium-binaries/releases/latest/download/$asset.tgz" | tar xz -C vendor/pdfium
echo "PDFium $(grep -E '^BUILD=' vendor/pdfium/VERSION | cut -d= -f2) -> vendor/pdfium"
