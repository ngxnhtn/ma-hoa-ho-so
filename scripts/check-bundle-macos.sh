#!/usr/bin/env bash
# Kiểm tra bộ cài macOS sau `pnpm tauri build` (ticket 09):
#   scripts/check-bundle-macos.sh [--run]
# --run: mở app vài giây và xem nó có mở kết nối mạng nào không (hiện cửa sổ app).
set -euo pipefail
cd "$(dirname "$0")/.."
app=$(ls -d target/release/bundle/macos/*.app | head -1)
dmg=$(ls target/release/bundle/dmg/*.dmg | head -1)
res="$app/Contents/Resources/bundled"
fail() { echo "LỖI: $*" >&2; exit 1; }

echo "== Đủ thứ đi kèm"
for f in pdfium/libpdfium.dylib tessdata/vie.traineddata tessdata/LICENSE tesseract/tesseract THIRD-PARTY-NOTICES.txt; do
  [[ -e "$res/$f" ]] || fail "thiếu $f"
done
echo "PDFium, vie.traineddata, Tesseract, giấy phép: có"

echo "== Không còn trỏ ra ngoài app (Homebrew, /usr/local)"
while IFS= read -r -d '' f; do
  if file "$f" | grep -q "Mach-O"; then
    if otool -L "$f" | tail -n +2 | grep -E "/opt/homebrew|/usr/local" >/dev/null; then
      fail "$(basename "$f") còn trỏ ra ngoài: $(otool -L "$f" | grep -E '/opt/homebrew|/usr/local' | head -3)"
    fi
  fi
done < <(find "$app" -type f -print0)
echo "không còn"

echo "== Chữ ký tạm (ad-hoc) hợp lệ"
codesign --verify --deep --strict "$app" && echo "hợp lệ"

echo "== Kích thước"
du -sh "$app" "$dmg"
size=$(stat -f%z "$dmg")
(( size < 500 * 1024 * 1024 )) || fail "bộ cài vượt 500MB"

echo "== OCR bằng PDFium, Tesseract và dữ liệu trong app"
sample=$(mktemp -d)/mau.pdf
cargo run -q --release -p engine --example sample_pdf -- 2 "$sample" >/dev/null
cargo build -q --release -p hoso
words=$(PDFIUM_LIB_DIR="$res/pdfium" TESSERACT_PATH="$res/tesseract/tesseract" TESSDATA_DIR="$res/tessdata" \
  PATH=/usr/bin:/bin target/release/hoso ocr "$sample" 2>/dev/null | grep -c '"text": "Bình' || true)
(( words > 0 )) || fail "OCR bằng thứ trong app không đọc ra chữ"
echo "đọc ra chữ ($words lần thấy \"Bình\" trên 2 trang mẫu)"

echo "== Không có thư viện gọi mạng"
if otool -L "$app/Contents/MacOS/"* | grep -iE "libcurl|CFNetwork" >/dev/null; then
  fail "app liên kết thư viện mạng: $(otool -L "$app/Contents/MacOS/"* | grep -iE 'libcurl|CFNetwork')"
fi
http=$(cargo tree -p hoso-app -e normal --prefix none 2>/dev/null | grep -E "^(reqwest|hyper|ureq|curl|isahc|attohttpc) " | sort -u || true)
[[ -z "$http" ]] || fail "app dùng thư viện HTTP: $http"
echo "không có (Tesseract trong app có liên kết libcurl của hệ thống nhưng chỉ đọc ảnh từ stdin)"

echo "== CSP cho giao diện nhận dữ liệu từ engine qua kênh IPC của Tauri"
# Bản dev (máy chủ Vite) không áp CSP. Bản đóng gói thiếu `connect-src ipc:` thì
# Tauri chuyển sang kênh dự phòng: ảnh trang đến dưới dạng mảng số, không hiện được.
csp=$(python3 -c "import json; print(json.load(open('app/src-tauri/tauri.conf.json'))['app']['security']['csp'])")
[[ "$csp" == *"connect-src "*"ipc:"*"http://ipc.localhost"* ]] || fail "CSP thiếu connect-src ipc: http://ipc.localhost: $csp"
echo "có"

if [[ "${1:-}" == "--run" ]]; then
  # Chỉ xem tiến trình chính của app lúc để yên; tiến trình mạng riêng của
  # WebKit và lúc OCR, xuất thì kiểm tra tay (nettop, Little Snitch).
  echo "== Mở app 15 giây, xem tiến trình app có mở kết nối mạng không"
  "$app/Contents/MacOS/hoso-app" >/dev/null 2>&1 &
  pid=$!
  sleep 15
  kill -0 "$pid" 2>/dev/null || fail "app sập khi mở (chạy thẳng $app/Contents/MacOS/hoso-app để xem lỗi)"
  conns=$(lsof -nP -a -i -p "$pid" 2>/dev/null | tail -n +2 || true)
  kill "$pid" 2>/dev/null || true
  [[ -z "$conns" ]] || fail "app mở kết nối mạng: $conns"
  echo "tiến trình app không mở kết nối mạng nào khi để yên"
fi
echo "OK"
