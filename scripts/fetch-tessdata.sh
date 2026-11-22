#!/usr/bin/env bash
# Tải dữ liệu tiếng Việt bản best của Tesseract (tessdata_best, Apache-2.0) vào
# vendor/tessdata. Chốt cứng commit và kiểm tra mã băm SHA-256: bộ cài phát
# hành kèm đúng file này. Chỉ cần mạng ở giai đoạn dev; app khi chạy hoàn toàn offline.
set -euo pipefail
cd "$(dirname "$0")/.."
commit=9ddc24e750eec0994223a9edc3fcb434a2244f3b
sha=b6b49293d95d0b6dbd8780174627e82c75be957b6f4ed9862155540d6b00bb45
file=$(mktemp)
trap 'rm -f "$file"' EXIT
curl -fsSL -o "$file" "https://github.com/tesseract-ocr/tessdata_best/raw/$commit/vie.traineddata"
actual=$( (command -v sha256sum >/dev/null && sha256sum "$file" || shasum -a 256 "$file") | cut -d' ' -f1)
[[ "$actual" == "$sha" ]] || { echo "Mã băm vie.traineddata không khớp: $actual (cần $sha)" >&2; exit 1; }
mkdir -p vendor/tessdata
mv "$file" vendor/tessdata/vie.traineddata
trap - EXIT
echo "vie.traineddata ($commit, mã băm khớp) -> vendor/tessdata"
