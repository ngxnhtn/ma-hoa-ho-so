// Tên từ đường dẫn (dùng cho hiển thị; logic theo Hồ sơ, Tài liệu ở chỗ khác).
/** Tên file/thư mục cuối của đường dẫn (cả `/` và `\`). */
export const baseName = (path: string) => path.split(/[\\/]/).pop() ?? path;

/** Tên file bỏ đuôi `.pdf` (tên Hồ sơ mới lấy theo file đầu tiên). */
export const nameStem = (path: string) => baseName(path).replace(/\.pdf$/i, "");

/** Chữ cái đầu làm tên file an toàn: bỏ ký tự cấm trên Windows/macOS. */
export function safeStem(name: string): string {
  const clean = name.replace(/[\\/:*?"<>|]/g, "_").trim();
  return clean === "" ? "ho-so" : clean;
}
