// Mẫu xuất: cách ghi ảnh trang của Bản đã che (kiểu màu, độ phân giải, chất
// lượng JPEG). Chọn trong Cài đặt (lưu trên máy), áp cho mọi lần xuất, cả Xuất
// tất cả. Dung lượng ghi kèm là số đo trên 6 Tài liệu mẫu (ticket 10).
import type { ColorMode, ExportOptions } from "./engine";

export type ExportPresetId = "original" | "balanced" | "smallest" | "custom";

/** Mẫu đang chọn, cùng các giá trị của mục Tuỳ chỉnh (giữ lại khi chọn mẫu khác). */
export interface ExportChoice {
  preset: ExportPresetId;
  custom: ExportOptions;
}

interface Preset {
  id: Exclude<ExportPresetId, "custom">;
  name: string;
  options: ExportOptions;
  hint: string;
}

export const EXPORT_PRESETS: Preset[] = [
  {
    id: "original",
    name: "Giữ nguyên",
    options: { color: "Color", max_dpi: null, jpeg_quality: 85 },
    hint: "màu, độ phân giải gốc · ~1,1 MB/trang",
  },
  {
    id: "balanced",
    name: "Cân bằng",
    options: { color: "Gray", max_dpi: 200, jpeg_quality: 75 },
    hint: "xám, 200 dpi · ~0,45 MB/trang",
  },
  {
    id: "smallest",
    name: "Nhẹ nhất",
    options: { color: "BlackWhite", max_dpi: 300, jpeg_quality: 85 },
    hint: "đen trắng, 300 dpi · ~0,16 MB/trang · dấu mộc, chữ ký nhạt có thể mất",
  },
];

export const DEFAULT_EXPORT_PRESET: ExportPresetId = "original";

export const COLOR_MODES: { id: ColorMode; name: string }[] = [
  { id: "Color", name: "Màu" },
  { id: "Gray", name: "Xám" },
  { id: "BlackWhite", name: "Đen trắng" },
];

/** Độ phân giải chọn được; `null`: độ phân giải gốc. */
export const DPI_CHOICES: (number | null)[] = [null, 300, 200, 150, 100, 75];

export const JPEG_QUALITIES = [95, 85, 75, 60, 50];

const DEFAULT_CHOICE: ExportChoice = { preset: DEFAULT_EXPORT_PRESET, custom: EXPORT_PRESETS[0].options };

/** Tuỳ chọn xuất của mẫu đang chọn. */
export function exportOptions(choice: ExportChoice): ExportOptions {
  return EXPORT_PRESETS.find((p) => p.id === choice.preset)?.options ?? choice.custom;
}

/** "màu, độ phân giải gốc, JPEG 85"; Đen trắng không có JPEG. */
export function describeExport(o: ExportOptions): string {
  const color = COLOR_MODES.find((c) => c.id === o.color)?.name.toLowerCase() ?? o.color;
  const dpi = o.max_dpi === null ? "độ phân giải gốc" : `${o.max_dpi} dpi`;
  return o.color === "BlackWhite" ? `${color}, ${dpi}` : `${color}, ${dpi}, JPEG ${o.jpeg_quality}`;
}

/** Tên mẫu kèm mô tả, cho chú thích nút Xuất: "Cân bằng (xám, 200 dpi, JPEG 75)". */
export function exportChoiceLabel(choice: ExportChoice): string {
  const name = EXPORT_PRESETS.find((p) => p.id === choice.preset)?.name ?? "Tuỳ chỉnh";
  return `${name} (${describeExport(exportOptions(choice))})`;
}

const KEY = "mau-xuat";

function validOptions(o: unknown): o is ExportOptions {
  const x = o as ExportOptions | null;
  return (
    typeof x === "object" &&
    x !== null &&
    COLOR_MODES.some((c) => c.id === x.color) &&
    DPI_CHOICES.includes(x.max_dpi) &&
    JPEG_QUALITIES.includes(x.jpeg_quality)
  );
}

export function loadExportChoice(): ExportChoice {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "null") as Partial<ExportChoice> | null;
    const known = saved?.preset === "custom" || EXPORT_PRESETS.some((p) => p.id === saved?.preset);
    if (saved && known && validOptions(saved.custom)) return { preset: saved.preset!, custom: saved.custom };
  } catch {
    // Giá trị hỏng: dùng mặc định.
  }
  return DEFAULT_CHOICE;
}

export function saveExportChoice(choice: ExportChoice) {
  localStorage.setItem(KEY, JSON.stringify(choice));
}
