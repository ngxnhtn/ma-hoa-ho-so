// Bảng đối chiếu: Nhãn và Giá trị gốc của mọi Thực thể, xuất riêng ra XLSX, CSV hay
// TXT (menu ⋯ của thanh công cụ). "Xuất tất cả" chỉ xuất kèm khi bật trong Cài đặt
// (lưu trên máy, mặc định tắt), vì bảng chứa Giá trị gốc dạng chữ.
import type { TableFormat } from "./engine";

/** Loại file trong hộp lưu; định dạng lấy theo đuôi file người dùng chọn. */
export const TABLE_FILTERS = [
  { name: "Excel (.xlsx)", extensions: ["xlsx"] },
  { name: "CSV (.csv)", extensions: ["csv"] },
  { name: "Văn bản (.txt)", extensions: ["txt"] },
];

/** Lựa chọn "Xuất tất cả kèm Bảng đối chiếu"; `null`: không xuất kèm (mặc định). */
export const TABLE_WITH_EXPORT_ALL: { id: TableFormat | null; name: string }[] = [
  { id: null, name: "Không" },
  { id: "Xlsx", name: "Excel (.xlsx)" },
  { id: "Csv", name: "CSV (.csv)" },
  { id: "Txt", name: "Văn bản (.txt)" },
];

const KEY = "bang-doi-chieu-xuat-tat-ca";

export function loadTableWithExportAll(): TableFormat | null {
  const saved = localStorage.getItem(KEY);
  return TABLE_WITH_EXPORT_ALL.find((o) => o.id !== null && o.id === saved)?.id ?? null;
}

export function saveTableWithExportAll(format: TableFormat | null) {
  if (format === null) localStorage.removeItem(KEY);
  else localStorage.setItem(KEY, format);
}
