#!/usr/bin/env bash
# Tải dữ liệu tiếng Việt bản best của Tesseract (tessdata_best, Apache-2.0) vào vendor/tessdata.
# Chỉ cần mạng ở giai đoạn dev; app khi chạy hoàn toàn offline.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p vendor/tessdata
curl -fsSL -o vendor/tessdata/vie.traineddata \
  https://github.com/tesseract-ocr/tessdata_best/raw/main/vie.traineddata
echo "vie.traineddata ($(wc -c < vendor/tessdata/vie.traineddata) byte) -> vendor/tessdata"
