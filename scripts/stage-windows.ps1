# Gom thứ đi kèm app Windows vào app/src-tauri/bundled/ để đóng gói (ticket 09):
#   pdfium/    pdfium.dll (từ vendor/, scripts/fetch-pdfium.sh)
#   tessdata/  vie.traineddata (từ vendor/, scripts/fetch-tessdata.sh)
#   tesseract/ tesseract.exe của UB Mannheim cùng mọi DLL đi kèm và giấy phép
# Cần Tesseract đã cài (choco install tesseract), mặc định ở C:\Program Files\Tesseract-OCR.
param([string]$TesseractDir = "C:\Program Files\Tesseract-OCR")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root "app\src-tauri\bundled"

$pdfium = Join-Path $root "vendor\pdfium\bin\pdfium.dll"
$tessdata = Join-Path $root "vendor\tessdata\vie.traineddata"
if (-not (Test-Path $pdfium)) { throw "Thiếu $pdfium: chạy scripts/fetch-pdfium.sh" }
if (-not (Test-Path $tessdata)) { throw "Thiếu $tessdata: chạy scripts/fetch-tessdata.sh" }
if (-not (Test-Path (Join-Path $TesseractDir "tesseract.exe"))) { throw "Không có Tesseract ở $TesseractDir (choco install tesseract)" }

if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force (Join-Path $out "pdfium"), (Join-Path $out "tessdata"), (Join-Path $out "tesseract\licenses") | Out-Null
Copy-Item $pdfium (Join-Path $out "pdfium")
Copy-Item (Join-Path $root "vendor\pdfium\LICENSE") (Join-Path $out "pdfium")
Copy-Item -Recurse (Join-Path $root "vendor\pdfium\licenses") (Join-Path $out "pdfium\licenses")
Copy-Item $tessdata (Join-Path $out "tessdata")

# tesseract.exe và mọi DLL cạnh nó (bản UB Mannheim để thư viện cùng thư mục).
Copy-Item (Join-Path $TesseractDir "tesseract.exe") (Join-Path $out "tesseract")
Get-ChildItem $TesseractDir -Filter *.dll | Copy-Item -Destination (Join-Path $out "tesseract")
foreach ($doc in @("doc", "licenses")) {
  $dir = Join-Path $TesseractDir $doc
  if (Test-Path $dir) { Copy-Item -Recurse "$dir\*" (Join-Path $out "tesseract\licenses") }
}
Get-ChildItem $TesseractDir -File | Where-Object { $_.Name -match '^(LICENSE|COPYING|NOTICE)' } |
  Copy-Item -Destination (Join-Path $out "tesseract\licenses")

# Tesseract trong app chạy được mà không cần bản đã cài.
$version = & (Join-Path $out "tesseract\tesseract.exe") --version 2>&1 | Select-Object -First 1
if ($LASTEXITCODE -ne 0) { throw "Tesseract trong app không chạy: $version" }
$size = (Get-ChildItem -Recurse $out | Measure-Object -Sum Length).Sum / 1MB
"$version chạy được; đã gom vào app\src-tauri\bundled: {0:N0} MB" -f $size
