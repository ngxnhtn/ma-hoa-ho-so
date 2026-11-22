// Danh sách Thực thể, nhóm theo Loại thực thể (Thực thể có Lần nhắc Cần duyệt
// lên đầu); Giữ lại, sửa (Loại, Tên loại, Nhãn tuỳ chỉnh), xoá. Bấm vào một
// Thực thể để mở các Lần nhắc của nó (tô sáng trên trang), nhảy tới, xác nhận,
// tách, gộp.
import { useEffect, useState } from "react";
import type { EntityEdit, EntityId, EntityType, EntityTypeInfo, EntityView, MentionRef } from "./engine";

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
  /** Ném lỗi khi Nhãn trùng (khi đó không đổi gì). */
  onEdit(id: EntityId, edit: EntityEdit): Promise<void>;
  onMerge(from: EntityId, into: EntityId): Promise<void>;
  onSplit(id: EntityId, indices: number[]): Promise<void>;
  onReviewed(at: MentionRef): Promise<void>;
}

/** Khung sửa đang mở: Loại, Tên loại và Nhãn tuỳ chỉnh đang gõ. */
interface Editing {
  id: EntityId;
  entityType: EntityType;
  category: string;
  label: string;
}

export function EntityList(p: Props) {
  const [editing, setEditing] = useState<Editing | null>(null);
  const [error, setError] = useState("");

  async function run(action: () => Promise<void>) {
    try {
      await action();
      setError("");
    } catch (e) {
      setError(String(e));
    }
  }

  async function saveEdit() {
    if (!editing) return;
    const { id, entityType, category, label } = editing;
    if (entityType === "Other" && !category.trim()) return setError("Đặt tên cho loại Khác (ví dụ: Trường học).");
    await run(async () => {
      await p.onEdit(id, {
        entityType,
        category: entityType === "Other" ? category.trim() : null,
        customLabel: label.trim() || null,
      });
      setEditing(null);
    });
  }

  function startEdit(e: EntityView) {
    setError("");
    setEditing({ id: e.id, entityType: e.entity_type, category: e.category ?? "", label: e.custom_label ?? "" });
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
      editing={editing?.id === e.id ? editing : null}
      onStartEdit={() => startEdit(e)}
      onChangeEdit={setEditing}
      onSaveEdit={saveEdit}
      run={run}
    />
  );
  return (
    <section style={{ display: "flex", flexDirection: "column", gap: 8 }}>
      <h3 style={{ margin: 0, fontSize: 15 }}>Thực thể</h3>
      <div style={{ fontSize: 12, color: "#666" }}>
        Ô vuông: Giữ lại (không che). ✎: đổi Loại, Nhãn tuỳ chỉnh. Bấm Nhãn để xem, tách, gộp các Lần nhắc.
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
  onStartEdit,
  onChangeEdit,
  onSaveEdit,
  run,
}: {
  entity: EntityView;
  p: Props;
  /** Khung sửa của Thực thể này, `null` khi không sửa. */
  editing: Editing | null;
  onStartEdit(): void;
  onChangeEdit(edit: Editing | null): void;
  onSaveEdit(): Promise<void>;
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
        <button
          onClick={() => (editing ? onChangeEdit(null) : onStartEdit())}
          title="Sửa: đổi Loại thực thể, Tên loại, Nhãn tuỳ chỉnh"
        >
          ✎
        </button>
        <button onClick={() => p.onRemove(e.id)} title="Xoá Thực thể: các Lần nhắc của nó sẽ không còn bị che">
          Xoá
        </button>
      </div>
      {editing && (
        <EntityEditor
          entityTypes={p.entityTypes}
          kept={e.kept}
          edit={editing}
          onChange={onChangeEdit}
          onSave={onSaveEdit}
        />
      )}
      {open && <EntityDetail entity={e} p={p} run={run} />}
    </li>
  );
}

/** Khung sửa Loại, Tên loại (Loại Khác) và Nhãn tuỳ chỉnh của một Thực thể. */
function EntityEditor({
  entityTypes,
  kept,
  edit,
  onChange,
  onSave,
}: {
  entityTypes: EntityTypeInfo[];
  kept: boolean;
  edit: Editing;
  onChange(edit: Editing | null): void;
  onSave(): Promise<void>;
}) {
  const keys = (ev: React.KeyboardEvent) => {
    if (ev.key === "Enter") void onSave();
    if (ev.key === "Escape") onChange(null);
  };
  return (
    <div
      style={{ margin: "4px 0 6px 22px", fontSize: 12, display: "grid", gridTemplateColumns: "auto 1fr", gap: 4, alignItems: "center" }}
    >
      <span>Loại</span>
      <select
        autoFocus
        value={edit.entityType}
        onChange={(ev) => onChange({ ...edit, entityType: ev.target.value as EntityType })}
        onKeyDown={keys}
      >
        {entityTypes.map((t) => (
          <option key={t.id} value={t.id}>
            {t.name}
          </option>
        ))}
      </select>
      {edit.entityType === "Other" && (
        <>
          <span>Tên loại</span>
          <input
            value={edit.category}
            onChange={(ev) => onChange({ ...edit, category: ev.target.value })}
            onKeyDown={keys}
            placeholder="Ví dụ: Trường học"
          />
        </>
      )}
      <span>Nhãn</span>
      <input
        value={edit.label}
        onChange={(ev) => onChange({ ...edit, label: ev.target.value })}
        onKeyDown={keys}
        disabled={kept}
        placeholder={kept ? "Giữ lại: không có Nhãn" : "Để trống: tự đánh số"}
        title="Nhãn tuỳ chỉnh: chữ hiện nguyên văn trên Bản đã che"
      />
      <span />
      <span style={{ display: "flex", gap: 4 }}>
        <button onClick={() => void onSave()}>Lưu</button>
        <button onClick={() => onChange(null)}>Huỷ</button>
      </span>
    </div>
  );
}

/** Các Lần nhắc của một Thực thể (Cần duyệt lên đầu) và các thao tác gộp, tách. */
function EntityDetail({ entity: e, p, run }: { entity: EntityView; p: Props; run(a: () => Promise<void>): Promise<void> }) {
  const [chosen, setChosen] = useState<number[]>([]);
  // Hồ sơ đổi (sửa, Hoàn tác…) thì chỉ số Lần nhắc có thể đã trỏ sang Lần nhắc khác.
  useEffect(() => setChosen([]), [e.mentions]);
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
      </div>
    </div>
  );
}

const listStyle: React.CSSProperties = { listStyle: "none", margin: 0, padding: 0, fontSize: 13 };
