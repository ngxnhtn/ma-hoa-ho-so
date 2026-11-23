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

/** Mọi lựa chọn trong Cài đặt: các mẫu có sẵn rồi Tuỳ chỉnh. */
export const EXPORT_CHOICES: { id: ExportPresetId; name: string; hint: string }[] = [
  ...EXPORT_PRESETS,
  { id: "custom", name: "Tuỳ chỉnh", hint: "tự chọn kiểu màu, độ phân giải, chất lượng" },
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

/** Ảnh Đen trắng là 1-bit nén Flate, không dùng chất lượng JPEG. */
export const usesJpeg = (color: ColorMode) => color !== "BlackWhite";

/** "màu, độ phân giải gốc, JPEG 85"; Đen trắng không có JPEG. */
export function describeExport(o: ExportOptions): string {
  const color = COLOR_MODES.find((c) => c.id === o.color)?.name.toLowerCase() ?? o.color;
  const dpi = o.max_dpi === null ? "độ phân giải gốc" : `${o.max_dpi} dpi`;
  return usesJpeg(o.color) ? `${color}, ${dpi}, JPEG ${o.jpeg_quality}` : `${color}, ${dpi}`;
}

/** Tên mẫu kèm mô tả, cho chú thích nút Xuất: "Cân bằng (xám, 200 dpi, JPEG 75)". */
export function exportChoiceLabel(choice: ExportChoice): string {
  const name = EXPORT_CHOICES.find((c) => c.id === choice.preset)?.name;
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

/** Mẫu đã lưu; phần nào hỏng (mẫu lạ, Tuỳ chỉnh sai giá trị) thì phần đó về mặc định. */
export function loadExportChoice(): ExportChoice {
  let saved: Partial<ExportChoice> | null = null;
  try {
    saved = JSON.parse(localStorage.getItem(KEY) ?? "null") as Partial<ExportChoice> | null;
  } catch {
    // Giá trị hỏng: dùng mặc định.
  }
  const preset = EXPORT_CHOICES.find((c) => c.id === saved?.preset)?.id ?? DEFAULT_CHOICE.preset;
  const custom = validOptions(saved?.custom) ? saved.custom : DEFAULT_CHOICE.custom;
  return { preset, custom };
}

export function saveExportChoice(choice: ExportChoice) {
  localStorage.setItem(KEY, JSON.stringify(choice));
}
