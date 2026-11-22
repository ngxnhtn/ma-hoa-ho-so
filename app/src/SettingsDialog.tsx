// Hộp Cài đặt: chọn các Loại thực thể được tự nhận diện (Đề xuất). Lưu trên
// máy (localStorage); mặc định Người và Khu vực.
import { useEffect } from "react";
import type { EntityType, EntityTypeInfo } from "./engine";

const TYPES_KEY = "loai-tu-nhan-dien";
const DEFAULT_TYPES: EntityType[] = ["Person", "Jurisdiction"];
/** Luật nhận diện không Đề xuất Loại này (muốn che thì đánh dấu tay). */
const NEVER_SUGGESTED: EntityType[] = ["BirthDate"];

export function loadSuggestTypes(): EntityType[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(TYPES_KEY) ?? "null");
    if (Array.isArray(saved)) return saved as EntityType[];
  } catch {
    // Giá trị hỏng: dùng mặc định.
  }
  return DEFAULT_TYPES;
}

export function saveSuggestTypes(types: EntityType[]) {
  localStorage.setItem(TYPES_KEY, JSON.stringify(types));
}

interface Props {
  entityTypes: EntityTypeInfo[];
  suggestTypes: EntityType[];
  onChange(types: EntityType[]): void;
  onClose(): void;
}

export function SettingsDialog(p: Props) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && p.onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [p]);

  const choosable = p.entityTypes.filter((t) => !NEVER_SUGGESTED.includes(t.id));
  const toggle = (id: EntityType, on: boolean) =>
    p.onChange(on ? [...p.suggestTypes, id] : p.suggestTypes.filter((x) => x !== id));

  return (
    <div
      onClick={p.onClose}
      style={{ position: "fixed", inset: 0, background: "rgba(0,0,0,0.3)", display: "grid", placeItems: "center", zIndex: 100 }}
    >
      <div
        role="dialog"
        aria-label="Cài đặt"
        onClick={(e) => e.stopPropagation()}
        style={{ background: "white", borderRadius: 8, padding: 16, width: 360, fontSize: 14, boxShadow: "0 8px 30px rgba(0,0,0,0.25)" }}
      >
        <h3 style={{ margin: "0 0 8px" }}>Cài đặt</h3>
        <div style={{ fontWeight: 600 }}>Tự nhận diện các Loại thực thể</div>
        <p style={{ margin: "4px 0 8px", fontSize: 12, color: "#555" }}>
          Dùng khi mở Tài liệu (nếu bật "Tự đề xuất khi mở") và khi bấm Đề xuất. Thực thể đã có không đổi; bật thêm Loại
          rồi bấm Đề xuất để nhận diện thêm.
        </p>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 4 }}>
          {choosable.map((t) => (
            <label key={t.id}>
              <input
                type="checkbox"
                checked={p.suggestTypes.includes(t.id)}
                onChange={(e) => toggle(t.id, e.target.checked)}
              />{" "}
              {t.name}
            </label>
          ))}
        </div>
        <p style={{ margin: "8px 0 0", fontSize: 12, color: "#555" }}>
          Ngày sinh không tự nhận diện; muốn che thì đánh dấu tay.
        </p>
        <div style={{ display: "flex", justifyContent: "flex-end", marginTop: 12 }}>
          <button onClick={p.onClose}>Đóng</button>
        </div>
      </div>
    </div>
  );
}
