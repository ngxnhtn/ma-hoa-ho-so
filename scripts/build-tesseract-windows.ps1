# Build Tesseract cho Windows bằng vcpkg (ticket 09), ra vendor\tesseract\:
#   tesseract.exe  một file, liên kết tĩnh: không cần DLL hay thư viện nào khác
#   licenses\      giấy phép của từng gói đã build vào (copyright của vcpkg)
# Không dùng bản cài sẵn của UB Mannheim: bản đó nạp libjbig (GPL, trái ADR-0002)
# và libcurl, libssh2 (thư viện mạng).
# vcpkg chốt ở một commit; mỗi gói của vcpkg kiểm tra mã băm SHA-512 của mã
# nguồn tải về. Cần Visual Studio (MSVC) và git. Đặt VCPKG_BINARY_SOURCES để
# dùng lại bản đã build ở lần trước.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$commit = "93ad765c7b66ab9ce97469ec23a90b15c3a14ee5"  # vcpkg 2026-11-21: tesseract 5.5.4, leptonica 1.87.0
$triplet = "x64-windows-static"
$vcpkg = Join-Path $root "vendor\vcpkg"
$out = Join-Path $root "vendor\tesseract"
# Gói chỉ có giấy phép GPL: không được build vào (ADR-0002).
$gplOnly = @("jbigkit")

if (-not (Test-Path (Join-Path $vcpkg ".git"))) {
  git init -q $vcpkg
  git -C $vcpkg remote add origin https://github.com/microsoft/vcpkg.git
}
git -C $vcpkg fetch -q --depth 1 origin $commit
if ($LASTEXITCODE -ne 0) { throw "Không tải được vcpkg $commit" }
git -C $vcpkg checkout -q --force FETCH_HEAD
& (Join-Path $vcpkg "bootstrap-vcpkg.bat") -disableMetrics
if ($LASTEXITCODE -ne 0) { throw "Không dựng được vcpkg" }

# [core] bỏ các tính năng mặc định của Tesseract: curl (đọc ảnh từ URL) và
# libarchive (tessdata nén); app gửi ảnh PGM qua stdin. Leptonica vẫn kèm gif,
# openjpeg, webp vì Tesseract đòi leptonica với tính năng mặc định.
& (Join-Path $vcpkg "vcpkg.exe") install "tesseract[core]:$triplet" --clean-after-build --disable-metrics
if ($LASTEXITCODE -ne 0) { throw "vcpkg không build được Tesseract" }

$installed = Join-Path $vcpkg "installed\$triplet"
$ports = @(Get-ChildItem (Join-Path $installed "share") -Directory |
  Where-Object { Test-Path (Join-Path $_.FullName "copyright") } | ForEach-Object Name | Sort-Object)
"Tesseract build từ các gói: $($ports -join ', ')"
$bad = @($ports | Where-Object { $gplOnly -contains $_ })
if ($bad.Count -gt 0) { throw "Bản build có gói GPL ($($bad -join ', ')): trái ADR-0002" }

if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force (Join-Path $out "licenses") | Out-Null
Copy-Item (Join-Path $installed "tools\tesseract\tesseract.exe") $out
foreach ($port in $ports) {
  New-Item -ItemType Directory -Force (Join-Path $out "licenses\$port") | Out-Null
  Copy-Item (Join-Path $installed "share\$port\copyright") (Join-Path $out "licenses\$port\copyright")
}
$version = & (Join-Path $out "tesseract.exe") --version 2>&1 | Select-Object -First 1
if ($LASTEXITCODE -ne 0) { throw "tesseract.exe vừa build không chạy: $version" }
"${version}: $out"
