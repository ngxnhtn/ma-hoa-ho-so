// Cách che Người: Che cả họ tên (Nhãn "Người #1") hoặc Che Tên gọi (họ, tên đệm
// vẫn đọc được: "Phạm Văn B"). Mặc định chọn trong Cài đặt (lưu trên máy), đổi
// riêng từng Tài liệu khi Duyệt.
import type { PersonRedaction } from "./engine";

/** `name`: nút ngắn ở cột Thực thể; `title`: tên đầy đủ (GLOSSARY). */
export const PERSON_REDACTIONS: { id: PersonRedaction; name: string; title: string; example: string }[] = [
  { id: "FullName", name: "Cả họ tên", title: "Che cả họ tên", example: "Người #1" },
  { id: "GivenName", name: "Tên gọi", title: "Che Tên gọi", example: "Phạm Văn B" },
];

/** Cách che khi Cài đặt chưa chọn gì. */
export const DEFAULT_PERSON_REDACTION: PersonRedaction = "GivenName";

const KEY = "cach-che-nguoi";

export function loadPersonRedaction(): PersonRedaction {
  const saved = localStorage.getItem(KEY);
  return PERSON_REDACTIONS.find((o) => o.id === saved)?.id ?? DEFAULT_PERSON_REDACTION;
}

export function savePersonRedaction(style: PersonRedaction) {
  localStorage.setItem(KEY, style);
}
