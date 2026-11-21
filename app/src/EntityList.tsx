// Danh sách Thực thể, nhóm theo Loại thực thể (Thực thể có Lần nhắc Cần duyệt
// lên đầu); Giữ lại, sửa Nhãn tuỳ chỉnh, xoá. Bấm vào một Thực thể để mở các
// Lần nhắc của nó (tô sáng trên trang), nhảy tới, xác nhận, tách, gộp, đổi Loại.
import { useState } from "react";
import type { EntityId, EntityType, EntityTypeInfo, EntityView, MentionRef } from "./engine";

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** Thực thể đang mở (tô sáng trên trang). */
  focused: EntityId | null;
  onFocus(id: EntityId | null): void;
  onGoTo(page: number): void;
  /** Nhảy tới một Lần nhắc và chọn nó trên trang. */
  onGoToMention(at: MentionRef, page: number): void;
  onRemove(id: EntityId): void;
  onKeep(id: EntityId, kept: boolean): void;
  /** `null`: bỏ Nhãn tuỳ chỉnh, quay về Nhãn tự động. Ném lỗi khi Nhãn trùng. */
  onRelabel(id: EntityId, label: string | null): Promise<void>;
  onMerge(from: EntityId, into: EntityId): Promise<void>;
  onSplit(id: EntityId, indices: number[]): Promise<void>;
  onSetType(id: EntityId, type: EntityType): Promise<void>;
  onReviewed(at: MentionRef): Promise<void>;
}

export function EntityList(p: Props) {
  const [editing, setEditing] = useState<{ id: EntityId; text: string } | null>(null);
  const [error, setError] = useState("");

  async function run(action: () => Promise<void>) {
    try {
      await action();
      setError("");
    } catch (e) {
      setError(String(e));
    }
  }

  async function saveLabel() {
    if (!editing) return;
    const { id, text } = editing;
    await run(async () => {
      await p.onRelabel(id, text.trim() || null);
      setEditing(null);
    });
  }

  if (p.entities.length === 0) {
    return <p style={{ fontSize: 13, color: "#666" }}>Chưa có Thực thể nào.</p>;
  }
  const review = p.entities.filter((e) => e.needs_review > 0);
  const row = (e: EntityView) => (
    <EntityRow
      key={e.id}
      entity={e}
      p={p}
      editing={editing?.id === e.id ? editing.text : null}
      onEdit={(text) => setEditing(text === null ? null : { id: e.id, text })}
      onSaveLabel={saveLabel}
      run={run}
    />
  );
  return (
    <section style={{ display: "flex", flexDirection: "column", gap: 8 }}>
      <h3 style={{ margin: 0, fontSize: 15 }}>Thực thể</h3>
      <div style={{ fontSize: 12, color: "#666" }}>
        Ô vuông: Giữ lại (không che). ✎: Nhãn tuỳ chỉnh. Bấm Nhãn để xem, tách, gộp các Lần nhắc.
      </div>
      {error && <div style={{ fontSize: 12, color: "#b91c1c" }}>{error}</div>}
      {review.length > 0 && (
        <div style={{ background: "#fffbeb", border: "1px solid #fcd34d", borderRadius: 4, padding: 4 }}>
          <div style={{ fontWeight: 600, fontSize: 13, color: "#92400e" }}>⚠ Cần duyệt</div>
          <ul style={listStyle}>{review.map(row)}</ul>
        </div>
      )}
      {p.entityTypes.map((t) => {
        const group = p.entities.filter((e) => e.entity_type === t.id && e.needs_review === 0);
        if (group.length === 0) return null;
        return (
          <div key={t.id}>
            <div style={{ fontWeight: 600, fontSize: 13 }}>{t.name}</div>
            <ul style={listStyle}>{group.map(row)}</ul>
          </div>
        );
      })}
    </section>
  );
}

function EntityRow({
  entity: e,
  p,
  editing,
  onEdit,
  onSaveLabel,
  run,
}: {
  entity: EntityView;
  p: Props;
  /** Chữ đang sửa của Nhãn tuỳ chỉnh, `null` khi không sửa. */
  editing: string | null;
  onEdit(text: string | null): void;
  onSaveLabel(): Promise<void>;
  run(action: () => Promise<void>): Promise<void>;
}) {
  const open = p.focused === e.id;
  return (
    <li style={{ color: e.kept ? "#888" : undefined, background: open ? "#fef3c7" : undefined }}>
      <div style={{ display: "flex", gap: 6, alignItems: "baseline" }}>
        <input
          type="checkbox"
          checked={e.kept}
          onChange={(ev) => p.onKeep(e.id, ev.target.checked)}
          title="Giữ lại: không che Thực thể này"
        />
        {editing !== null ? (
          <input
            autoFocus
            value={editing}
            onChange={(ev) => onEdit(ev.target.value)}
            onKeyDown={(ev) => {
              if (ev.key === "Enter") void onSaveLabel();
              if (ev.key === "Escape") onEdit(null);
            }}
            onBlur={() => void onSaveLabel()}
            placeholder="Để trống: tự đánh số"
            style={{ width: 120 }}
          />
        ) : (
          <a
            href="#"
            onClick={(ev) => {
              ev.preventDefault();
              p.onFocus(open ? null : e.id);
              if (!open) p.onGoTo(e.first_page);
            }}
            style={{ whiteSpace: "nowrap", fontStyle: e.custom_label ? "italic" : undefined }}
            title={e.custom_label ? "Nhãn tuỳ chỉnh" : "Xem các Lần nhắc"}
          >
            {open ? "▾ " : "▸ "}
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
        <span style={{ color: "#666" }}>
          {e.needs_review > 0 && <span style={{ color: "#b45309" }}>⚠{e.needs_review} </span>}
          {e.mention_count}×
        </span>
        <button onClick={() => onEdit(e.custom_label ?? "")} title="Đặt Nhãn tuỳ chỉnh" disabled={e.kept}>
          ✎
        </button>
        <button onClick={() => p.onRemove(e.id)} title="Xoá Thực thể: các Lần nhắc của nó sẽ không còn bị che">
          Xoá
        </button>
      </div>
      {open && <EntityDetail entity={e} p={p} run={run} />}
    </li>
  );
}

/** Các Lần nhắc của một Thực thể (Cần duyệt lên đầu) và các thao tác gộp, tách, đổi Loại. */
function EntityDetail({ entity: e, p, run }: { entity: EntityView; p: Props; run(a: () => Promise<void>): Promise<void> }) {
  const [chosen, setChosen] = useState<number[]>([]);
  const order = e.mentions.map((_, i) => i).sort((a, b) => Number(e.mentions[b].needs_review) - Number(e.mentions[a].needs_review));
  const others = p.entities.filter((o) => o.id !== e.id && o.entity_type === e.entity_type);
  const toggle = (i: number) => setChosen((c) => (c.includes(i) ? c.filter((x) => x !== i) : [...c, i]));
  return (
    <div style={{ margin: "4px 0 6px 22px", fontSize: 12, display: "flex", flexDirection: "column", gap: 4 }}>
      <ul style={{ ...listStyle, maxHeight: 220, overflow: "auto" }}>
        {order.map((i) => {
          const m = e.mentions[i];
          const at = { entity: e.id, index: i };
          return (
            <li key={i} style={{ display: "flex", gap: 4, alignItems: "baseline" }}>
              <input type="checkbox" checked={chosen.includes(i)} onChange={() => toggle(i)} title="Chọn để tách" />
              <a
                href="#"
                onClick={(ev) => (ev.preventDefault(), p.onGoToMention(at, m.page))}
                style={{ flex: 1, color: m.needs_review ? "#b45309" : undefined }}
                title="Nhảy tới Lần nhắc này"
              >
                {m.needs_review && "⚠ "}“{m.text}” — tr. {m.page + 1}
              </a>
              {m.needs_review && (
                <button onClick={() => void run(() => p.onReviewed(at))} title="Đúng là Thực thể này: bỏ cờ Cần duyệt">
                  ✓
                </button>
              )}
            </li>
          );
        })}
      </ul>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 4 }}>
        <button
          disabled={chosen.length === 0}
          onClick={() =>
            void run(async () => {
              await p.onSplit(e.id, chosen);
              setChosen([]);
            })
          }
          title="Chuyển các Lần nhắc đã chọn sang một Thực thể mới"
        >
          Tách {chosen.length > 0 ? `${chosen.length} Lần nhắc` : ""}
        </button>
        <select
          value=""
          disabled={others.length === 0}
          onChange={(ev) => void run(() => p.onMerge(e.id, Number(ev.target.value)))}
          title="Gộp Thực thể này vào một Thực thể khác cùng Loại"
        >
          <option value="">Gộp vào…</option>
          {others.map((o) => (
            <option key={o.id} value={o.id}>
              {o.label ?? "Giữ lại"} — {o.value}
            </option>
          ))}
        </select>
        <select
          value={e.entity_type}
          onChange={(ev) => void run(() => p.onSetType(e.id, ev.target.value as EntityType))}
          title="Đổi Loại thực thể"
        >
          {p.entityTypes.map((t) => (
            <option key={t.id} value={t.id}>
              {t.name}
            </option>
          ))}
        </select>
      </div>
    </div>
  );
}

const listStyle: React.CSSProperties = { listStyle: "none", margin: 0, padding: 0, fontSize: 13 };
