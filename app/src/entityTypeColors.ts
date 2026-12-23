// Màu chấm của mỗi Nhãn che (danh sách Thực thể, menu bôi đen chữ, Vùng che vẽ
// tay mang Con dấu, chữ ký). Giá trị là biến màu trong styles.css, để đổi màu
// (hay thêm giao diện tối) chỉ sửa một chỗ.
import type { EntityType } from "./engine";

export const TYPE_COLOR: Record<EntityType, string> = {
  Person: "var(--t-person)",
  Address: "var(--t-address)",
  DocumentNumber: "var(--t-docnum)",
  IdNumber: "var(--t-id)",
  Jurisdiction: "var(--t-juris)",
  Organization: "var(--t-org)",
  Other: "var(--t-other)",
};

/** Màu của Nhãn che Con dấu, chữ ký (chỉ có ở Vùng che không gắn Thực thể). */
export const SEAL_COLOR = "var(--t-seal)";
/**
 * Cùng màu `--t-seal` dạng hex cho Konva: canvas không đọc được biến CSS.
 * Phải khớp `--t-seal` trong styles.css.
 */
export const SEAL_STROKE = "#db2777";
