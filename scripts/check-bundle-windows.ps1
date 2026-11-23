# Kiểm tra bộ cài Windows sau `pnpm tauri build` (ticket 09): cài thật bộ cài
# setup .exe (NSIS, không hỏi), rồi OCR một Tài liệu mẫu bằng PDFium, Tesseract và dữ liệu
# đã cài, không dùng bản Tesseract nào khác trên máy.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
function Fail($msg) { Write-Error "LỖI: $msg"; exit 1 }

$setup = Get-ChildItem "target\release\bundle\nsis\*-setup.exe" | Select-Object -First 1
if (-not $setup) { Fail "không có bộ cài setup .exe" }
"== Kích thước: {0:N0} MB" -f ($setup.Length / 1MB)
if ($setup.Length -ge 500MB) { Fail "bộ cài vượt 500MB" }

# Chỉ để lại thư mục của Windows và cargo trong PATH: thiếu DLL nào trong app thì lộ ra.
$env:PATH = "$env:SystemRoot\System32;$env:SystemRoot;$env:USERPROFILE\.cargo\bin"

"== Cài bộ cài"
# Cài cho người dùng hiện tại (installMode currentUser): vào %LOCALAPPDATA%\<tên app>.
$p = Start-Process $setup.FullName -ArgumentList "/S" -Wait -PassThru
if ($p.ExitCode -ne 0) { Fail "cài thất bại (mã $($p.ExitCode))" }
$exe = Get-ChildItem "$env:LOCALAPPDATA", "$env:ProgramFiles" -Filter "hoso-app.exe" -Recurse -Depth 2 -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $exe) { Fail "không thấy hoso-app.exe sau khi cài" }
$res = Join-Path $exe.DirectoryName "bundled"
"đã cài vào $($exe.DirectoryName)"

"== Đủ thứ đi kèm"
foreach ($f in @("pdfium\pdfium.dll", "tessdata\vie.traineddata", "tessdata\LICENSE", "tesseract\tesseract.exe", "THIRD-PARTY-NOTICES.txt")) {
  if (-not (Test-Path (Join-Path $res $f))) { Fail "thiếu $f" }
}
"PDFium, vie.traineddata, Tesseract: có"

"== OCR bằng PDFium, Tesseract và dữ liệu đã cài"
$sample = Join-Path $env:TEMP "mau.pdf"
cargo run -q --release -p engine --example sample_pdf -- 2 $sample | Out-Null
cargo build -q --release -p hoso
$env:PDFIUM_LIB_DIR = Join-Path $res "pdfium"
$env:TESSERACT_PATH = Join-Path $res "tesseract\tesseract.exe"
$env:TESSDATA_DIR = Join-Path $res "tessdata"
# CLI in JSON theo UTF-8; PowerShell mặc định đọc theo bảng mã của console.
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$errors = Join-Path $env:TEMP "ocr-loi.txt"
$json = & target\release\hoso.exe ocr $sample 2>$errors
if ($LASTEXITCODE -ne 0) { Get-Content $errors -Tail 20; Fail "OCR bằng thứ đã cài thất bại (mã $LASTEXITCODE)" }
$found = ($json | Select-String -Pattern '"text": "Bình' -AllMatches).Matches.Count
if ($found -eq 0) { $json | Select-Object -First 30; Fail "OCR bằng thứ đã cài không đọc ra chữ" }
"đọc ra chữ ($found lần thấy `"Bình`" trên 2 trang mẫu)"
"OK"
