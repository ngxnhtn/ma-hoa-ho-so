#!/usr/bin/env python3
"""Sinh app/src-tauri/bundled/THIRD-PARTY-NOTICES.txt: mọi thư viện Rust được build
vào app (theo hệ điều hành đang build) và mọi gói JS chạy trong giao diện, kèm
giấy phép và văn bản giấy phép của từng thư viện. Chạy sau scripts/stage-*.

Thư viện đi kèm dạng file riêng (PDFium, Tesseract và thư viện của nó,
vie.traineddata) có giấy phép trong thư mục của chúng trong bundled/.
"""

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "app/src-tauri/bundled/THIRD-PARTY-NOTICES.txt"
LICENSE_WORDS = ("LICEN", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE")
# Văn bản chuẩn (SPDX) cho gói chỉ ghi mã giấy phép mà không kèm văn bản.
SPDX = ROOT / "scripts/licenses/spdx"


def run(command: list[str], cwd: Path | None = None) -> str:
    """Đầu ra của lệnh, đọc theo UTF-8 (trên Windows mặc định là cp1252)."""
    return subprocess.run(command, cwd=cwd, capture_output=True, encoding="utf-8", check=True).stdout


def license_texts(directory: Path) -> list[tuple[str, str]]:
    files = sorted(f for f in directory.iterdir() if f.is_file() and any(w in f.name.upper() for w in LICENSE_WORDS))
    return [(f.name, f.read_text(encoding="utf-8", errors="replace").strip()) for f in files]


def rust_crates() -> list[dict]:
    """Thư viện Rust mà hoso-app thực sự dùng khi chạy (không kể build, test)."""
    host = next(l.split(": ")[1] for l in run(["rustc", "-vV"]).splitlines() if l.startswith("host: "))
    meta = json.loads(run(["cargo", "metadata", "--format-version", "1", "--filter-platform", host], cwd=ROOT))
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    workspace = set(meta["workspace_members"])
    start = next(i for i in workspace if packages[i]["name"] == "hoso-app")
    seen, todo = set(), [start]
    while todo:
        node = nodes[todo.pop()]
        for dep in node["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]) and dep["pkg"] not in seen:
                seen.add(dep["pkg"])
                todo.append(dep["pkg"])
    crates = []
    for pid in sorted(seen - workspace, key=lambda i: (packages[i]["name"], packages[i]["version"])):
        p = packages[pid]
        crates.append({
            "name": f'{p["name"]} {p["version"]}',
            "license": p.get("license") or f'xem {p.get("license_file")}',
            "authors": ", ".join(p.get("authors") or []),
            "texts": license_texts(Path(p["manifest_path"]).parent),
        })
    return crates


def js_packages() -> list[dict]:
    """Gói JS được đóng vào giao diện (dependencies của app, không kể devDependencies)."""
    # Trên Windows pnpm là pnpm.cmd: cần đường dẫn đầy đủ.
    out = run([shutil.which("pnpm") or "pnpm", "licenses", "list", "--prod", "--json"], cwd=ROOT / "app")
    packages = []
    for license, entries in json.loads(out).items():
        for e in entries:
            if e["name"].startswith("@types/"):
                continue  # chỉ là kiểu cho TypeScript, không vào bản build
            directory = Path(e["paths"][0])
            packages.append({"name": f'{e["name"]} {e["versions"][0]}', "license": license, "authors": "", "texts": license_texts(directory)})
    return sorted(packages, key=lambda p: p["name"])


def main() -> None:
    sys.stdout.reconfigure(encoding="utf-8")
    parts = [
        "Ẩn danh hồ sơ: thông báo về phần mềm bên thứ ba",
        "",
        "App dùng các thư viện mã nguồn mở dưới đây, theo giấy phép của từng thư viện.",
        "PDFium, Tesseract (cùng thư viện của nó) và vie.traineddata đi kèm dạng file",
        "riêng; giấy phép của chúng nằm trong các thư mục pdfium/, tesseract/licenses/",
        "và tessdata/ cạnh file này.",
    ]
    standard: set[str] = set()
    for title, items in [("Thư viện Rust", rust_crates()), ("Gói JavaScript", js_packages())]:
        parts += ["", "=" * 78, f"{title} ({len(items)})", "=" * 78]
        for item in items:
            parts += ["", "-" * 78, f'{item["name"]}  [{item["license"]}]', "-" * 78]
            for name, text in item["texts"]:
                parts += [f"({name})", text, ""]
            if not item["texts"]:
                ids = [i for i in re.findall(r"[A-Za-z0-9.\-]+", item["license"]) if (SPDX / f"{i}.txt").exists()]
                if not ids:
                    raise SystemExit(f'{item["name"]}: không có văn bản giấy phép {item["license"]}; thêm vào {SPDX}')
                standard.update(ids)
                parts.append(f'Bản quyền: {item["authors"] or "các tác giả của gói"}. Giấy phép {item["license"]}: '
                             f'văn bản chuẩn ở Phụ lục cuối file.')
    if standard:
        parts += ["", "=" * 78, "Phụ lục: văn bản chuẩn của các giấy phép (SPDX)", "=" * 78]
        for license in sorted(standard):
            parts += ["", "-" * 78, license, "-" * 78, (SPDX / f"{license}.txt").read_text(encoding="utf-8").strip()]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(parts) + "\n", encoding="utf-8")
    print(f"Đã ghi {OUT.relative_to(ROOT)} ({OUT.stat().st_size // 1024} KB; văn bản chuẩn: {', '.join(sorted(standard)) or 'không cần'})")


if __name__ == "__main__":
    main()
