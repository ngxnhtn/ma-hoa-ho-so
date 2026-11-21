// Danh sách Thực thể, nhóm theo Loại thực thể; Giữ lại, sửa Nhãn tuỳ chỉnh, xoá.
import { useState } from "react";
import type { EntityId, EntityTypeInfo, EntityView } from "./engine";

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  onGoTo(page: number): void;
  onRemove(id: EntityId): void;
  onKeep(id: EntityId, kept: boolean): void;
  /** `null`: bỏ Nhãn tuỳ chỉnh, quay về Nhãn tự động. Ném lỗi khi Nhãn trùng. */
  onRelabel(id: EntityId, label: string | null): Promise<void>;
}

export function EntityList(p: Props) {
  const [editing, setEditing] = useState<{ id: EntityId; text: string } | null>(null);
  const [error, setError] = useState("");

  async function saveLabel() {
    if (!editing) return;
    try {
      await p.onRelabel(editing.id, editing.text.trim() || null);
      setEditing(null);
      setError("");
    } catch (e) {
      setError(String(e));
    }
  }

  if (p.entities.length === 0) {
    return <p style={{ fontSize: 13, color: "#666" }}>Chưa có Thực thể nào.</p>;
  }
  return (
    <section style={{ display: "flex", flexDirection: "column", gap: 8 }}>
      <h3 style={{ margin: 0, fontSize: 15 }}>Thực thể</h3>
      <div style={{ fontSize: 12, color: "#666" }}>
        Ô vuông: Giữ lại (không che). ✎: đặt Nhãn tuỳ chỉnh (để trống để tự đánh số).
      </div>
      {error && <div style={{ fontSize: 12, color: "#b91c1c" }}>{error}</div>}
      {p.entityTypes.map((t) => {
        const group = p.entities.filter((e) => e.entity_type === t.id);
        if (group.length === 0) return null;
        return (
          <div key={t.id}>
            <div style={{ fontWeight: 600, fontSize: 13 }}>{t.name}</div>
            <ul style={{ listStyle: "none", margin: 0, padding: 0, fontSize: 13 }}>
              {group.map((e) => (
                <li key={e.id} style={{ display: "flex", gap: 6, alignItems: "baseline", color: e.kept ? "#888" : undefined }}>
                  <input
                    type="checkbox"
                    checked={e.kept}
                    onChange={(ev) => p.onKeep(e.id, ev.target.checked)}
                    title="Giữ lại: không che Thực thể này"
                  />
                  {editing?.id === e.id ? (
                    <input
                      autoFocus
                      value={editing.text}
                      onChange={(ev) => setEditing({ id: e.id, text: ev.target.value })}
                      onKeyDown={(ev) => {
                        if (ev.key === "Enter") void saveLabel();
                        if (ev.key === "Escape") setEditing(null);
                      }}
                      onBlur={() => void saveLabel()}
                      placeholder="Để trống: tự đánh số"
                      style={{ width: 120 }}
                    />
                  ) : (
                    <a
                      href="#"
                      onClick={(ev) => (ev.preventDefault(), p.onGoTo(e.first_page))}
                      style={{ whiteSpace: "nowrap", fontStyle: e.custom_label ? "italic" : undefined }}
                      title={e.custom_label ? "Nhãn tuỳ chỉnh" : undefined}
                    >
                      {e.label ?? "Giữ lại"}
                    </a>
                  )}
                  <span style={{ flex: 1 }}>
                    {e.value}
                    {e.suggested && (
                      <span title="Từ Đề xuất của nhận diện tự động, hãy soát lại" style={{ marginLeft: 4, fontSize: 11, color: "#2563eb" }}>
                        Đề xuất
                      </span>
                    )}
                  </span>
                  <span style={{ color: "#666" }}>{e.mention_count}×</span>
                  <button
                    onClick={() => setEditing({ id: e.id, text: e.custom_label ?? "" })}
                    title="Đặt Nhãn tuỳ chỉnh"
                    disabled={e.kept}
                  >
                    ✎
                  </button>
                  <button onClick={() => p.onRemove(e.id)} title="Xoá Thực thể: các Lần nhắc của nó sẽ không còn bị che">
                    Xoá
                  </button>
                </li>
              ))}
            </ul>
          </div>
        );
      })}
    </section>
  );
}
