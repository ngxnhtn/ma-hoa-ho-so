#!/usr/bin/env python3
"""Gom thứ đi kèm app macOS vào app/src-tauri/bundled/ để đóng gói:

- pdfium/   thư viện PDFium (từ vendor/, scripts/fetch-pdfium.sh)
- tessdata/ vie.traineddata (từ vendor/, scripts/fetch-tessdata.sh)
- tesseract/ chương trình Tesseract của Homebrew cùng mọi thư viện nó cần
  (không kể thư viện hệ thống), đường dẫn sửa thành @loader_path để chạy được
  ở bất kỳ đâu, ký tạm (ad-hoc), kèm giấy phép của từng thư viện.

Cần `brew install tesseract`. Bản build chạy được trên macOS từ phiên bản mà
Homebrew trên máy build nhắm tới (máy build macOS 14 thì app chạy từ macOS 14).
"""

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "app/src-tauri/bundled"
SYSTEM = ("/usr/lib/", "/System/")


def run(*args: str) -> str:
    return subprocess.run(args, check=True, capture_output=True, text=True).stdout


def references(binary: Path) -> list[str]:
    """Các thư viện `binary` cần (theo `otool -L`), trừ chính nó."""
    lines = run("otool", "-L", str(binary)).splitlines()[1:]
    refs = [line.strip().split(" (")[0] for line in lines]
    own_id = run("otool", "-D", str(binary)).splitlines()[1:]
    return [r for r in refs if r not in own_id]


def rpaths(binary: Path) -> list[str]:
    out = run("otool", "-l", str(binary)).splitlines()
    return [out[i + 2].split()[1] for i, line in enumerate(out) if "LC_RPATH" in line]


def resolve(ref: str, referrer: Path) -> Path:
    """Tìm file thật của thư viện `ref` mà `referrer` (file thật) cần."""
    if ref.startswith("@loader_path/"):
        return (referrer.parent / ref.removeprefix("@loader_path/")).resolve()
    if ref.startswith("@rpath/"):
        name = ref.removeprefix("@rpath/")
        for rp in rpaths(referrer) + ["@loader_path"]:
            base = referrer.parent if rp.startswith("@loader_path") else Path(rp)
            candidate = base / rp.removeprefix("@loader_path").lstrip("/") / name if rp.startswith("@loader_path") else base / name
            if candidate.exists():
                return candidate.resolve()
        sys.exit(f"Không tìm thấy {ref} (cần bởi {referrer})")
    return Path(ref).resolve()


def stage_tesseract(dest: Path) -> None:
    program = Path(shutil.which("tesseract") or sys.exit("Không có tesseract: brew install tesseract")).resolve()
    dest.mkdir(parents=True)
    copied: dict[str, Path] = {}  # tên thư viện -> file thật đã chép
    todo = [program]
    while todo:
        real = todo.pop()
        for ref in references(real):
            if ref.startswith(SYSTEM):
                continue
            name = Path(ref).name
            if name not in copied:
                copied[name] = resolve(ref, real)
                todo.append(copied[name])

    shutil.copy2(program, dest / "tesseract")
    for name, real in copied.items():
        shutil.copy2(real, dest / name)

    for file in [dest / "tesseract", *(dest / n for n in copied)]:
        file.chmod(0o755)
        if file.name != "tesseract":
            run("install_name_tool", "-id", f"@loader_path/{file.name}", str(file))
        for ref in references(file):
            if not ref.startswith(SYSTEM):
                run("install_name_tool", "-change", ref, f"@loader_path/{Path(ref).name}", str(file))
        for rp in rpaths(file):
            run("install_name_tool", "-delete_rpath", rp, str(file))
        run("codesign", "--force", "--sign", "-", str(file))

    # Giấy phép của từng gói Homebrew đã chép: file giấy phép trong gói, kèm
    # sbom.spdx.json (ghi giấy phép của gói); gói không kèm văn bản giấy phép
    # (leptonica) thì lấy bản lưu trong scripts/licenses/.
    licenses = dest / "licenses"
    for real in [program, *copied.values()]:
        parts = real.parts
        if "Cellar" not in parts:
            continue
        formula_dir = Path(*parts[: parts.index("Cellar") + 3])
        target = licenses / formula_dir.parent.name
        target.mkdir(parents=True, exist_ok=True)
        for f in formula_dir.iterdir():
            if f.is_file() and (f.name == "sbom.spdx.json" or any(k in f.name.upper() for k in ("LICEN", "COPYING", "NOTICE", "COPYRIGHT"))):
                shutil.copy2(f, target / f.name)
        stored = ROOT / "scripts/licenses" / f"{formula_dir.parent.name}-license.txt"
        if stored.exists():
            shutil.copy2(stored, target / stored.name)
        if not any(f.name != "sbom.spdx.json" for f in target.iterdir()):
            sys.exit(f"Không có văn bản giấy phép của {formula_dir.parent.name}: thêm vào scripts/licenses/")


def check(dest: Path) -> None:
    """Tesseract trong app không còn trỏ ra ngoài và chạy được."""
    for file in dest.iterdir():
        if file.is_file() and (file.suffix == ".dylib" or file.name == "tesseract"):
            outside = [r for r in references(file) if not r.startswith(SYSTEM + ("@loader_path/",))]
            if outside:
                sys.exit(f"{file.name} còn trỏ ra ngoài app: {outside}")
    version = subprocess.run(
        [str(dest / "tesseract"), "--version"], capture_output=True, text=True, env={"PATH": "/usr/bin:/bin"}
    )
    if version.returncode != 0:
        sys.exit(f"Tesseract trong app không chạy: {version.stderr}")
    print(version.stdout.splitlines()[0], "chạy được từ", dest)


def main() -> None:
    pdfium = ROOT / "vendor/pdfium/lib/libpdfium.dylib"
    tessdata = ROOT / "vendor/tessdata/vie.traineddata"
    for f, script in [(pdfium, "fetch-pdfium.sh"), (tessdata, "fetch-tessdata.sh")]:
        if not f.exists():
            sys.exit(f"Thiếu {f}: chạy scripts/{script}")
    shutil.rmtree(OUT, ignore_errors=True)
    (OUT / "pdfium").mkdir(parents=True)
    shutil.copy2(pdfium, OUT / "pdfium")
    # Ký tạm như mọi thứ khác trong app (bản tải về mang chữ ký riêng của nơi build).
    run("codesign", "--force", "--sign", "-", str(OUT / "pdfium" / pdfium.name))
    shutil.copytree(ROOT / "vendor/pdfium/licenses", OUT / "pdfium/licenses", dirs_exist_ok=True)
    shutil.copy2(ROOT / "vendor/pdfium/LICENSE", OUT / "pdfium/LICENSE")
    (OUT / "tessdata").mkdir()
    shutil.copy2(tessdata, OUT / "tessdata")
    shutil.copy2(ROOT / "scripts/licenses/tessdata_best-LICENSE.txt", OUT / "tessdata/LICENSE")
    stage_tesseract(OUT / "tesseract")
    check(OUT / "tesseract")
    # Thông báo về thư viện Rust, JS (cần `pnpm install` trong app/ trước).
    subprocess.run([sys.executable, str(ROOT / "scripts/third-party-notices.py")], check=True)
    size = sum(f.stat().st_size for f in OUT.rglob("*") if f.is_file())
    print(f"Đã gom vào {OUT.relative_to(ROOT)}: {size / 1e6:.0f} MB")


if __name__ == "__main__":
    main()
