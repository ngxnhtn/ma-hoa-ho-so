// Bảng đối chiếu: Nhãn và Giá trị gốc của mọi Thực thể, xuất riêng ra XLSX, CSV hay
// TXT (menu ⋯ của thanh công cụ). "Xuất tất cả" chỉ xuất kèm khi bật trong Cài đặt
// (lưu trên máy, mặc định tắt), vì bảng chứa Giá trị gốc dạng chữ.
import type { TableFormat } from "./engine";

/** Các định dạng, theo thứ tự hiện trong menu và Cài đặt. */
export const TABLE_FORMATS: { id: TableFormat; name: string; extension: string; hint: string }[] = [
  { id: "Xlsx", name: "Excel (.xlsx)", extension: "xlsx", hint: "Dùng với Excel: giữ nguyên số 0 đầu số giấy tờ, điện thoại." },
  {
    id: "Csv",
    name: "CSV (.csv)",
    extension: "csv",
    hint: "Cho phần mềm khác. Excel có thể bỏ số 0 đầu, và tách sai cột khi máy đặt khu vực Việt Nam.",
  },
  { id: "Txt", name: "Văn bản (.txt)", extension: "txt", hint: "Mỗi Thực thể một dòng, đọc bằng mọi trình soạn thảo." },
];

const KEY = "bang-doi-chieu-xuat-tat-ca";

/** Định dạng Bảng đối chiếu xuất kèm khi Xuất tất cả; `null`: không xuất kèm (mặc định). */
export function loadExportAllTableFormat(): TableFormat | null {
  const saved = localStorage.getItem(KEY);
  return TABLE_FORMATS.find((f) => f.id === saved)?.id ?? null;
}

export function saveExportAllTableFormat(format: TableFormat | null) {
  if (format === null) localStorage.removeItem(KEY);
  else localStorage.setItem(KEY, format);
}
