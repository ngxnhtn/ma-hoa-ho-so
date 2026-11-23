# Gom thứ đi kèm app Windows vào app/src-tauri/bundled/ để đóng gói (ticket 09):
#   pdfium/    pdfium.dll (từ vendor/, scripts/fetch-pdfium.sh)
#   tessdata/  vie.traineddata (từ vendor/, scripts/fetch-tessdata.sh)
#   tesseract/ tesseract.exe của UB Mannheim cùng đúng những DLL nó nạp (lần
#              theo bảng import, không chép cả thư mục cài), kèm giấy phép.
# Dừng nếu tesseract.exe cần thư viện chỉ có giấy phép GPL (ADR-0002).
# Cần Tesseract đã cài (choco install tesseract), mặc định ở C:\Program Files\Tesseract-OCR.
param([string]$TesseractDir = "C:\Program Files\Tesseract-OCR")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root "app\src-tauri\bundled"

# Thư viện chỉ có giấy phép GPL: không được đi kèm app (ADR-0002).
$gplOnly = @("libjbig")
# Thư viện LGPL: được đi kèm dạng DLL riêng, kèm giấy phép.
$lgpl = @("libiconv", "libintl", "libidn2", "libunistring", "libgnutls", "libnettle", "libhogweed", "libgmp")

# Tên các DLL mà file PE (.exe, .dll) nạp: bảng import và bảng nạp trễ.
function Get-PeImports([string]$path) {
  $b = [IO.File]::ReadAllBytes($path)
  $pe = [BitConverter]::ToInt32($b, 0x3C)
  $sectionCount = [BitConverter]::ToUInt16($b, $pe + 6)
  $optionalSize = [BitConverter]::ToUInt16($b, $pe + 20)
  $optional = $pe + 24
  $dirs = if ([BitConverter]::ToUInt16($b, $optional) -eq 0x20b) { $optional + 112 } else { $optional + 96 }
  $sections = $optional + $optionalSize
  $toOffset = {
    param($rva)
    for ($i = 0; $i -lt $sectionCount; $i++) {
      $s = $sections + 40 * $i
      $va = [BitConverter]::ToUInt32($b, $s + 12)
      $size = [Math]::Max([BitConverter]::ToUInt32($b, $s + 8), [BitConverter]::ToUInt32($b, $s + 16))
      if ($rva -ge $va -and $rva -lt $va + $size) { return $rva - $va + [BitConverter]::ToUInt32($b, $s + 20) }
    }
    throw "RVA $rva nằm ngoài các section của $path"
  }
  $readName = { param($offset) $end = [Array]::IndexOf($b, [byte]0, $offset); [Text.Encoding]::ASCII.GetString($b, $offset, $end - $offset) }
  $names = @()
  # (thư mục dữ liệu, cỡ một mục, vị trí tên DLL trong mục): import thường, nạp trễ.
  foreach ($t in @(@(1, 20, 12), @(13, 32, 4))) {
    $rva = [BitConverter]::ToUInt32($b, $dirs + 8 * $t[0])
    if ($rva -eq 0) { continue }
    $entry = & $toOffset $rva
    while (($nameRva = [BitConverter]::ToUInt32($b, $entry + $t[2])) -ne 0) {
      $names += & $readName (& $toOffset $nameRva)
      $entry += $t[1]
    }
  }
  $names
}

$pdfium = Join-Path $root "vendor\pdfium\bin\pdfium.dll"
$tessdata = Join-Path $root "vendor\tessdata\vie.traineddata"
if (-not (Test-Path $pdfium)) { throw "Thiếu ${pdfium}: chạy scripts/fetch-pdfium.sh" }
if (-not (Test-Path $tessdata)) { throw "Thiếu ${tessdata}: chạy scripts/fetch-tessdata.sh" }
if (-not (Test-Path (Join-Path $TesseractDir "tesseract.exe"))) { throw "Không có Tesseract ở $TesseractDir (choco install tesseract)" }

# Các DLL đi kèm Tesseract mà tesseract.exe nạp (trực tiếp hay gián tiếp);
# DLL không có trong thư mục cài là của Windows.
$needed = [ordered]@{}
$todo = [Collections.Generic.Queue[string]]::new()
$todo.Enqueue((Join-Path $TesseractDir "tesseract.exe"))
while ($todo.Count -gt 0) {
  foreach ($dll in Get-PeImports $todo.Dequeue()) {
    $local = Join-Path $TesseractDir $dll
    if ((Test-Path $local) -and -not $needed.Contains($dll.ToLower())) {
      $needed[$dll.ToLower()] = (Get-Item $local).Name
      $todo.Enqueue($local)
    }
  }
}
"tesseract.exe nạp $($needed.Count) DLL đi kèm:"
$needed.Values | Sort-Object | ForEach-Object {
  $name = $_
  $note = if ($lgpl | Where-Object { $name -like "$_*" }) { "  (LGPL)" } else { "" }
  "  $name$note"
}
$bad = @($needed.Values | Where-Object { $name = $_; $gplOnly | Where-Object { $name -like "$_*" } })
if ($bad.Count -gt 0) { throw "tesseract.exe cần thư viện GPL ($($bad -join ', ')): trái ADR-0002, không đóng gói" }

if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force (Join-Path $out "pdfium"), (Join-Path $out "tessdata"), (Join-Path $out "tesseract\licenses") | Out-Null
Copy-Item $pdfium (Join-Path $out "pdfium")
Copy-Item (Join-Path $root "vendor\pdfium\LICENSE") (Join-Path $out "pdfium")
Copy-Item -Recurse (Join-Path $root "vendor\pdfium\licenses") (Join-Path $out "pdfium\licenses")
Copy-Item $tessdata (Join-Path $out "tessdata")
Copy-Item (Join-Path $root "scripts\licenses\tessdata_best-LICENSE.txt") (Join-Path $out "tessdata\LICENSE")

Copy-Item (Join-Path $TesseractDir "tesseract.exe") (Join-Path $out "tesseract")
$needed.Values | ForEach-Object { Copy-Item (Join-Path $TesseractDir $_) (Join-Path $out "tesseract") }
foreach ($doc in @("doc", "licenses")) {
  $dir = Join-Path $TesseractDir $doc
  if (Test-Path $dir) { Copy-Item -Recurse "$dir\*" (Join-Path $out "tesseract\licenses") }
}
Get-ChildItem $TesseractDir -File | Where-Object { $_.Name -match '(LICEN|COPYING|NOTICE)' } |
  Copy-Item -Destination (Join-Path $out "tesseract\licenses")

# Thông báo về thư viện Rust, JS (cần `pnpm install` trong app\ trước).
python (Join-Path $root "scripts\third-party-notices.py")
if ($LASTEXITCODE -ne 0) { throw "Không sinh được THIRD-PARTY-NOTICES.txt" }

# Tesseract trong app chạy được mà không cần bản đã cài.
$version = & (Join-Path $out "tesseract\tesseract.exe") --version 2>&1 | Select-Object -First 1
if ($LASTEXITCODE -ne 0) { throw "Tesseract trong app không chạy: $version" }
$size = (Get-ChildItem -Recurse $out | Measure-Object -Sum Length).Sum / 1MB
"$version chạy được; đã gom vào app\src-tauri\bundled: {0:N0} MB" -f $size
