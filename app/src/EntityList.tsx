// Danh sách Thực thể, nhóm theo Loại thực thể (Thực thể có Lần nhắc Cần duyệt
// lên đầu). Mỗi dòng: chấm màu Loại, Nhãn, Giá trị gốc, số Lần nhắc; rê chuột
// hiện Giữ lại, Sửa (Loại, Tên loại, Nhãn tuỳ chỉnh), Xoá. Bấm vào một Thực thể
// để mở các Lần nhắc của nó (tô sáng trên trang), nhảy tới, xác nhận, tách, gộp.
import { useEffect, useState } from "react";
import { Check, Eye, EyeOff, Pencil, Scissors, Sparkles, Tags, Trash2, TriangleAlert } from "lucide-react";
import type { EntityEdit, EntityId, EntityType, EntityTypeInfo, EntityView, MentionRef } from "./engine";

/** Màu chấm của mỗi Loại thực thể (biến màu trong styles.css). */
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

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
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
    return (
      <div className="empty">
        <Tags size={28} strokeWidth={1.5} className="empty-icon" />
        <p>{p.caseReady ? "Chưa có Thực thể nào." : "Chờ OCR xong để duyệt Thực thể."}</p>
        {p.caseReady && (
          <p className="hint" style={{ marginTop: 4 }}>
            Bôi đen chữ trên trang, dùng Tìm để che, hoặc bấm Đề xuất để nhận diện tự động.
          </p>
        )}
      </div>
    );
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
    <section>
      <p className="hint" style={{ margin: "4px 4px 0" }}>
        Bấm một Thực thể để xem các Lần nhắc, tách hoặc gộp.
      </p>
      {error && (
        <p className="error-text" style={{ margin: "6px 4px 0" }}>
          {error}
        </p>
      )}
      {review.length > 0 && (
        <div className="review-box">
          <div className="group-title">
            <span style={{ display: "flex", alignItems: "center", gap: 4 }}>
              <TriangleAlert size={12} /> Cần duyệt
            </span>
            <span>{review.length}</span>
          </div>
          <ul className="list">{review.map(row)}</ul>
        </div>
      )}
      {p.entityTypes.map((t) => {
        const group = p.entities.filter((e) => e.entity_type === t.id && e.needs_review === 0);
        if (group.length === 0) return null;
        return (
          <div key={t.id}>
            <div className="group-title">
              <span>{t.name}</span>
              <span>{group.length}</span>
            </div>
            <ul className="list">{group.map(row)}</ul>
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
  const toggle = () => {
    p.onFocus(open ? null : e.id);
    if (!open) p.onGoTo(e.first_page);
  };
  return (
    <li>
      <div
        className={`entity-row${e.kept ? " kept" : ""}`}
        role="button"
        tabIndex={0}
        aria-expanded={open}
        onClick={toggle}
        onKeyDown={(ev) => ev.target === ev.currentTarget && (ev.key === "Enter" || ev.key === " ") && (ev.preventDefault(), toggle())}
        title={open ? "Đóng" : "Xem các Lần nhắc (tô sáng trên trang)"}
      >
        <span className="type-dot" style={{ background: TYPE_COLOR[e.entity_type] }} />
        <span className={`entity-label${e.custom_label ? " custom" : ""}`} title={e.custom_label ? "Nhãn tuỳ chỉnh" : undefined}>
          {e.label ?? "Giữ lại"}
        </span>
        <span className="entity-value" title={e.value}>
          {e.value}
        </span>
        {e.suggested && (
          <span title="Từ Đề xuất của nhận diện tự động, hãy soát lại" style={{ display: "flex", color: "var(--text-faint)" }}>
            <Sparkles size={12} />
          </span>
        )}
        {e.needs_review > 0 && (
          <span className="badge badge-warn" title={`${e.needs_review} Lần nhắc Cần duyệt`}>
            <TriangleAlert size={11} />
            {e.needs_review}
          </span>
        )}
        <span className="entity-count" title={`${e.mention_count} Lần nhắc`}>
          {e.mention_count}
        </span>
        <span className="row-actions" onClick={(ev) => ev.stopPropagation()}>
          <button
            className="btn btn-ghost btn-icon btn-sm"
            aria-pressed={e.kept}
            onClick={() => p.onKeep(e.id, !e.kept)}
            title={e.kept ? "Đang Giữ lại (không che). Bấm để che lại" : "Giữ lại: không che Thực thể này"}
            aria-label={e.kept ? "Che lại" : "Giữ lại"}
          >
            {e.kept ? <EyeOff size={14} /> : <Eye size={14} />}
          </button>
          <button
            className="btn btn-ghost btn-icon btn-sm"
            aria-pressed={editing !== null}
            onClick={() => (editing ? onChangeEdit(null) : onStartEdit())}
            title="Sửa Loại thực thể, Tên loại, Nhãn tuỳ chỉnh"
            aria-label="Sửa"
          >
            <Pencil size={14} />
          </button>
          <button
            className="btn btn-danger btn-icon btn-sm"
            onClick={() => p.onRemove(e.id)}
            title="Xoá Thực thể: các Lần nhắc của nó sẽ không còn bị che (Hoàn tác được)"
            aria-label="Xoá"
          >
            <Trash2 size={14} />
          </button>
        </span>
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
    <div className="entity-panel">
      <div className="form-grid">
        <label htmlFor="edit-type">Loại</label>
        <select
          id="edit-type"
          className="field"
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
            <label htmlFor="edit-category">Tên loại</label>
            <input
              id="edit-category"
              className="field"
              value={edit.category}
              onChange={(ev) => onChange({ ...edit, category: ev.target.value })}
              onKeyDown={keys}
              placeholder="Ví dụ: Trường học"
            />
          </>
        )}
        <label htmlFor="edit-label">Nhãn</label>
        <input
          id="edit-label"
          className="field"
          value={edit.label}
          onChange={(ev) => onChange({ ...edit, label: ev.target.value })}
          onKeyDown={keys}
          disabled={kept}
          placeholder={kept ? "Giữ lại: không có Nhãn" : "Để trống: tự đánh số"}
          title="Nhãn tuỳ chỉnh: chữ hiện nguyên văn trên Bản đã che"
        />
      </div>
      <div className="actions" style={{ justifyContent: "flex-end", marginTop: 8 }}>
        <button className="btn btn-sm" onClick={() => onChange(null)}>
          Huỷ
        </button>
        <button className="btn btn-primary btn-sm" onClick={() => void onSave()}>
          Lưu
        </button>
      </div>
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
    <div className="entity-panel">
      <ul className="list" style={{ maxHeight: 240, overflow: "auto" }}>
        {order.map((i) => {
          const m = e.mentions[i];
          const at = { entity: e.id, index: i };
          return (
            <li key={i} className={`mention-row${m.needs_review ? " review" : ""}`}>
              <input
                type="checkbox"
                checked={chosen.includes(i)}
                onChange={() => toggle(i)}
                title="Chọn để tách"
                aria-label={`Chọn Lần nhắc ${i + 1} để tách`}
              />
              <span
                className="mention-text"
                role="link"
                tabIndex={0}
                onClick={() => p.onGoToMention(at, m.page)}
                onKeyDown={(ev) => ev.key === "Enter" && p.onGoToMention(at, m.page)}
                title="Nhảy tới Lần nhắc này"
              >
                {m.needs_review && <TriangleAlert size={12} style={{ marginRight: 4, verticalAlign: -1 }} />}“{m.text}”
              </span>
              <span className="page-ref">tr. {m.page + 1}</span>
              {m.needs_review && (
                <button
                  className="btn btn-sm"
                  onClick={() => void run(() => p.onReviewed(at))}
                  title="Đúng là Thực thể này: bỏ cờ Cần duyệt"
                >
                  <Check size={14} />
                  Đúng
                </button>
              )}
            </li>
          );
        })}
      </ul>
      <div className="actions" style={{ marginTop: 8 }}>
        <button
          className="btn btn-sm"
          disabled={chosen.length === 0}
          onClick={() =>
            void run(async () => {
              await p.onSplit(e.id, chosen);
              setChosen([]);
            })
          }
          title="Chuyển các Lần nhắc đã chọn sang một Thực thể mới"
        >
          <Scissors size={14} />
          Tách {chosen.length > 0 ? `${chosen.length} Lần nhắc` : ""}
        </button>
        <select
          className="field"
          style={{ height: "var(--control-h-sm)", flex: 1, fontSize: "var(--text-sm)" }}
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
