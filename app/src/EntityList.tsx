// Danh sách Thực thể, nhóm theo Loại thực thể.
import type { EntityId, EntityTypeInfo, EntityView } from "./engine";

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  onGoTo(page: number): void;
  onRemove(id: EntityId): void;
  onKeep(id: EntityId, kept: boolean): void;
}

export function EntityList(p: Props) {
  if (p.entities.length === 0) {
    return <p style={{ fontSize: 13, color: "#666" }}>Chưa có Thực thể nào.</p>;
  }
  return (
    <section style={{ display: "flex", flexDirection: "column", gap: 8 }}>
      <h3 style={{ margin: 0, fontSize: 15 }}>Thực thể</h3>
      <div style={{ fontSize: 12, color: "#666" }}>Đánh dấu ô vuông để Giữ lại (không che).</div>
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
                  <a href="#" onClick={(ev) => (ev.preventDefault(), p.onGoTo(e.first_page))} style={{ whiteSpace: "nowrap" }}>
                    {e.label ?? "Giữ lại"}
                  </a>
                  <span style={{ flex: 1 }}>
                    {e.value}
                    {e.suggested && (
                      <span title="Từ Đề xuất của nhận diện tự động, hãy soát lại" style={{ marginLeft: 4, fontSize: 11, color: "#2563eb" }}>
                        Đề xuất
                      </span>
                    )}
                  </span>
                  <span style={{ color: "#666" }}>{e.mention_count}×</span>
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
