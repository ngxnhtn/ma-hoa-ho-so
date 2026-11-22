// Màu chấm của mỗi Loại thực thể (danh sách Thực thể, menu bôi đen chữ). Giá
// trị là biến màu trong styles.css, để đổi màu (hay thêm giao diện tối) chỉ
// sửa một chỗ.
import type { EntityType } from "./engine";

export const TYPE_COLOR: Record<EntityType, string> = {
  Person: "var(--t-person)",
  Address: "var(--t-address)",
  IdNumber: "var(--t-id)",
  DocumentNumber: "var(--t-docnum)",
  BirthDate: "var(--t-birth)",
  Contact: "var(--t-contact)",
  LicensePlate: "var(--t-plate)",
  BankAccount: "var(--t-bank)",
  Organization: "var(--t-org)",
  Jurisdiction: "var(--t-juris)",
  Other: "var(--t-other)",
};
