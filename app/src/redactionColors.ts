// 5 preset màu che (bộ con Okabe–Ito, phân biệt được với người mù màu thường
// gặp); mỗi preset chốt sẵn màu chữ Tên nhãn tương phản ≥ 4.5:1. Hex khớp
// `engine/src/color.rs` (test engine đối chiếu file này).
import type { RedactionColor } from "./engine";

export interface RedactionColorInfo {
  id: RedactionColor;
  name: string;
  fill: string;
  text: string;
  /** Màu chữ Tên nhãn, để hiện trong chú thích. */
  textName: "trắng" | "đen";
}

const BY_ID: Record<RedactionColor, Omit<RedactionColorInfo, "id">> = {
  Black: { name: "Đen", fill: "#000000", text: "#ffffff", textName: "trắng" },
  Yellow: { name: "Vàng", fill: "#F0E442", text: "#000000", textName: "đen" },
  Blue: { name: "Xanh dương", fill: "#0072B2", text: "#ffffff", textName: "trắng" },
  Vermilion: { name: "Đỏ son", fill: "#D55E00", text: "#000000", textName: "đen" },
  Green: { name: "Xanh lá", fill: "#009E73", text: "#000000", textName: "đen" },
};

const ORDER: RedactionColor[] = ["Black", "Yellow", "Blue", "Vermilion", "Green"];

export const REDACTION_COLORS: RedactionColorInfo[] = ORDER.map((id) => ({ id, ...BY_ID[id] }));

export function redactionColor(id: RedactionColor): RedactionColorInfo {
  return { id, ...BY_ID[id] };
}
