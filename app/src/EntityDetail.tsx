// Màn chi tiết một Thực thể, thay chỗ danh sách ở thẻ Thực thể: Giá trị gốc,
// Nhãn che, Tên nhãn tuỳ chỉnh, Che / Giữ lại sửa ngay tại chỗ; gộp, xoá; các Lần
// nhắc (Chưa chắc lên đầu, kèm câu hỏi "là ai?") với chữ quanh nó, để bỏ, tách.
import { useEffect, useId, useRef, useState } from "react";
import { Check, ChevronLeft, ChevronRight, Scissors, Sparkles, Trash2, TriangleAlert, X } from "lucide-react";
import type {
  EntityEdit,
  EntityId,
  EntityType,
  EntityTypeInfo,
  EntityView,
  MentionRef,
  CaseDocumentInfo,
  RedactionColor,
} from "./engine";
import { RoleSelect } from "./RoleSelect";
import { REDACTION_COLORS, redactionColor } from "./redactionColors";
import { NeedsReviewQuestion } from "./NeedsReview";
import type { Choice } from "./NeedsReview";

interface Props {
  entity: EntityView;
  entityTypes: EntityTypeInfo[];
  /** Mọi Thực thể (để chọn Thực thể gộp vào). */
  entities: EntityView[];
  /** Vị trí trong danh sách đang lọc, xếp; `null` khi Thực thể không có trong đó. */
  position: { index: number; total: number } | null;
  onPrev: (() => void) | null;
  onNext: (() => void) | null;
  onBack(): void;
  /** Chỉ số Lần nhắc của Thực thể này đang chọn trên trang. */
  selectedMention: number | null;
  onGoToMention(at: MentionRef, page: number): void;
  onKeep(id: EntityId, kept: boolean): void;
  onRemove(id: EntityId): void;
  /** Ném lỗi khi Tên nhãn trùng (khi đó không đổi gì). */
  onEdit(id: EntityId, edit: EntityEdit): Promise<void>;
  onMerge(from: EntityId, into: EntityId): Promise<void>;
  onSplit(id: EntityId, indices: number[]): Promise<void>;
  /** Trả lời "là ai?" cho một Lần nhắc Chưa chắc. */
  onChoose(at: MentionRef, choice: Choice): void;
  onRemoveMention(at: MentionRef): Promise<void>;
  /** Gán vai trò cho Người (một bước Hoàn tác). */
  onRole(id: EntityId, role: string | null): Promise<void>;
  /** Đặt màu che (một bước Hoàn tác). */
  onColor(id: EntityId, color: RedactionColor): Promise<void>;
  /** Mở từ danh sách: đưa con trỏ phím vào màn chi tiết (Esc, Tab dùng được ngay). */
  takeFocus: boolean;
  /** Các Tài liệu của Hồ sơ, theo thứ tự thêm vào: nhóm Lần nhắc theo Tài liệu. */
  documents: CaseDocumentInfo[];
  /** Tài liệu đang xem (đánh dấu "đang xem"). */
  currentDoc: number;
}

export function EntityDetail(p: Props) {
  const e = p.entity;
  const id = useId();
  const [error, setError] = useState("");
  /** Nhãn che vừa chọn là Khác nhưng chưa có Nhãn che tự đặt: chờ gõ xong mới lưu. */
  const [pendingOther, setPendingOther] = useState(false);
  const [category, setCategory] = useState(e.category ?? "");
  const [label, setLabel] = useState(e.custom_label ?? "");
  const [chosen, setChosen] = useState<number[]>([]);
  const listRef = useRef<HTMLUListElement>(null);
  const rootRef = useRef<HTMLDivElement>(null);

  // Sang Thực thể khác (‹ ›) hay Hồ sơ đổi (sửa, Hoàn tác…): lấy lại giá trị đã
  // lưu; chỉ số Lần nhắc có thể đã trỏ sang Lần nhắc khác.
  useEffect(() => setCategory(e.category ?? ""), [e.id, e.category]);
  useEffect(() => setLabel(e.custom_label ?? ""), [e.id, e.custom_label]);
  useEffect(() => setPendingOther(false), [e.id, e.entity_type]);
  useEffect(() => setChosen([]), [e.mentions]);
  useEffect(() => setError(""), [e.id]);

  useEffect(() => {
    if (p.takeFocus) rootRef.current?.focus({ preventScroll: true });
    // Chỉ lúc mở màn chi tiết.
  }, []);

  // Lần nhắc vừa chọn trên trang: cuộn tới.
  useEffect(() => {
    if (p.selectedMention === null) return;
    listRef.current?.querySelector(`[data-mention="${p.selectedMention}"]`)?.scrollIntoView({ block: "nearest" });
  }, [p.selectedMention]);

  async function run(action: () => Promise<void>) {
    try {
      await action();
      setError("");
    } catch (err) {
      setError(String(err));
    }
  }

  /** Lưu Nhãn che, Nhãn che tự đặt, Tên nhãn tuỳ chỉnh (giá trị chưa truyền thì giữ như cũ). */
  function save(change: Partial<EntityEdit>) {
    const edit: EntityEdit = {
      entityType: e.entity_type,
      category: e.category,
      customLabel: e.custom_label,
      ...change,
    };
    if (edit.entityType !== "Other") edit.category = null;
    void run(() => p.onEdit(e.id, edit));
  }

  function changeType(t: EntityType) {
    if (t === "Other" && !e.category && !category.trim()) {
      setPendingOther(true);
      setError("");
      return;
    }
    setPendingOther(false);
    save({ entityType: t, category: t === "Other" ? category.trim() || e.category : null });
  }

  function saveCategory() {
    const c = category.trim();
    if (!c) {
      if (pendingOther) return setError("Đặt Nhãn che tự đặt cho Khác (ví dụ: Trường học).");
      return setCategory(e.category ?? "");
    }
    if (pendingOther || c !== e.category) save({ entityType: "Other", category: c });
  }

  function saveLabel() {
    const l = label.trim();
    if (l !== (e.custom_label ?? "")) save({ customLabel: l || null });
  }

  /** Enter lưu, Esc trả lại giá trị đã lưu (không quay về danh sách). */
  const editKeys = (revert: () => void) => (ev: React.KeyboardEvent<HTMLInputElement>) => {
    if (ev.key === "Enter") ev.currentTarget.blur();
    if (ev.key === "Escape") {
      ev.stopPropagation();
      revert();
      setTimeout(() => (document.activeElement as HTMLElement | null)?.blur());
    }
  };

  const typeShown: EntityType = pendingOther ? "Other" : e.entity_type;
  const order = e.mentions.map((_, i) => i).sort((a, b) => Number(e.mentions[b].needs_review) - Number(e.mentions[a].needs_review));
  /** Lần nhắc nhóm theo Tài liệu (theo thứ tự thêm); bấm Lần nhắc ở Tài liệu
   * khác thì DocumentView chuyển sang tab đó. */
  const groups = p.documents
    .map((d) => ({
      doc: d,
      indices: order.filter((i) => {
        const pg = e.mentions[i].page;
        return pg >= d.start && pg < d.end;
      }),
    }))
    .filter((g) => g.indices.length > 0);
  const others = p.entities.filter((o) => o.id !== e.id && o.entity_type === e.entity_type && o.kept === e.kept);
  const toggle = (i: number) => setChosen((c) => (c.includes(i) ? c.filter((x) => x !== i) : [...c, i]));

  /** Một Lần nhắc; `base` là trang đầu của Tài liệu chứa nó (hiển thị số trang theo Tài liệu đó). */
  const renderMention = (i: number, base: number) => {
    const m = e.mentions[i];
    const at = { entity: e.id, index: i };
    const selected = p.selectedMention === i;
    return (
      <li
        key={i}
        data-mention={i}
        className={`mention-item${m.needs_review ? " uncertain" : ""}${selected ? " selected" : ""}`}
      >
        <input
          type="checkbox"
          checked={chosen.includes(i)}
          onChange={() => toggle(i)}
          title="Chọn để tách"
          aria-label={`Chọn Lần nhắc ${i + 1} để tách`}
        />
        <button className="mention-body" onClick={() => p.onGoToMention(at, m.page)} title="Xem trên trang">
          <span className="page-ref">
            {m.needs_review && <TriangleAlert size={11} />}tr. {m.page + 1 - base}
          </span>
          <span className="mention-context">
            {m.before && "…"}
            {m.before}
            <mark className={`mention-mark${e.kept ? " kept" : ""}${m.needs_review ? " uncertain" : ""}`}>{m.text}</mark>
            {m.after}
            {/* Chỉ còn dấu câu (hết trang) thì không có gì để lược. */}
            {m.after.includes(" ") && "…"}
          </span>
        </button>
        <span className="mention-actions">
          <button
            className="btn btn-ghost btn-icon btn-sm mention-remove"
            onClick={() => void run(() => p.onRemoveMention(at))}
            title="Bỏ Lần nhắc này: chỗ này không bị che nữa (Hoàn tác được)"
            aria-label="Bỏ Lần nhắc này"
          >
            <X size={14} />
          </button>
        </span>
        {m.needs_review && (
          <NeedsReviewQuestion
            item={{ at, owner: e, mention: m }}
            entities={p.entities}
            full={false}
            onChoose={p.onChoose}
            docStart={base}
          />
        )}
      </li>
    );
  };

  return (
    <div
      className="detail"
      ref={rootRef}
      tabIndex={-1}
      aria-label={`Thực thể ${e.value}`}
      onKeyDown={(ev) => {
        if (ev.key === "Escape") p.onBack();
      }}
    >
      <div className="detail-nav">
        <button className="btn btn-ghost btn-sm" onClick={p.onBack} title="Quay lại danh sách (Esc)">
          <ChevronLeft size={14} />
          Danh sách
        </button>
        <span className="detail-pos">{p.position && `${p.position.index + 1}/${p.position.total}`}</span>
        <button
          className="btn btn-ghost btn-icon btn-sm"
          onClick={() => p.onPrev?.()}
          disabled={!p.onPrev}
          title="Thực thể trước"
          aria-label="Thực thể trước"
        >
          <ChevronLeft size={16} />
        </button>
        <button
          className="btn btn-ghost btn-icon btn-sm"
          onClick={() => p.onNext?.()}
          disabled={!p.onNext}
          title="Thực thể sau"
          aria-label="Thực thể sau"
        >
          <ChevronRight size={16} />
        </button>
      </div>

      <div className="detail-scroll">
        <header className="detail-head">
          <h2 className="detail-value">
            <span className="type-dot" style={{ background: redactionColor(e.color).fill }} />
            {e.value}
          </h2>
          {e.suggested && (
            <p className="hint detail-origin">
              <Sparkles size={12} /> Từ Đề xuất, hãy soát lại
            </p>
          )}
        </header>

        <div className="form-grid detail-form">
          <label htmlFor={`${id}-type`}>Nhãn che</label>
          <select
            id={`${id}-type`}
            className="field field-sm"
            value={typeShown}
            onChange={(ev) => changeType(ev.target.value as EntityType)}
          >
            {p.entityTypes.map((t) => (
              <option key={t.id} value={t.id}>
                {t.name}
              </option>
            ))}
          </select>
          {typeShown === "Other" && (
            <>
              <label htmlFor={`${id}-category`}>Nhãn che tự đặt</label>
              <input
                id={`${id}-category`}
                className="field field-sm"
                value={category}
                autoFocus={pendingOther}
                onChange={(ev) => setCategory(ev.target.value)}
                onBlur={saveCategory}
                onKeyDown={editKeys(() => {
                  setCategory(e.category ?? "");
                  setPendingOther(false);
                })}
                placeholder="Ví dụ: Trường học"
              />
            </>
          )}
          <label htmlFor={`${id}-label`}>Tên nhãn</label>
          <input
            id={`${id}-label`}
            className="field field-sm"
            value={label}
            onChange={(ev) => setLabel(ev.target.value)}
            onBlur={saveLabel}
            onKeyDown={editKeys(() => setLabel(e.custom_label ?? ""))}
            disabled={e.kept}
            placeholder={
              e.kept ? "Giữ lại: không có Tên nhãn" : e.custom_label ? "Để trống: Tên nhãn tự động" : `${e.label} (tự động)`
            }
            title="Tên nhãn tuỳ chỉnh: chữ hiện nguyên văn trên Bản đã che. Để trống: Tên nhãn tự động"
          />
          <span className="form-label">Trên Bản đã che</span>
          <div className="segmented" role="radiogroup" aria-label="Che hay Giữ lại">
            <button role="radio" aria-checked={!e.kept} onClick={() => e.kept && p.onKeep(e.id, false)}>
              Che
            </button>
            <button
              role="radio"
              aria-checked={e.kept}
              onClick={() => !e.kept && p.onKeep(e.id, true)}
              title="Giữ lại: không che Thực thể này (ví dụ tên thẩm phán)"
            >
              Giữ lại
            </button>
          </div>
          {e.entity_type === "Person" && (
            <>
              <label htmlFor={`${id}-role`}>Vai trò</label>
              <RoleSelect id={`${id}-role`} value={e.role} onChange={(r) => void run(() => p.onRole(e.id, r))} />
            </>
          )}
          <span className="form-label">Màu che</span>
          <div className="color-picker" role="radiogroup" aria-label="Màu che">
            {REDACTION_COLORS.map((c) => {
              const on = e.color === c.id;
              return (
                <button
                  key={c.id}
                  type="button"
                  role="radio"
                  aria-checked={on}
                  className={`color-option${on ? " on" : ""}`}
                  title={`Ô che màu ${c.name} (chữ ${c.textName})`}
                  onClick={() => !on && void run(() => p.onColor(e.id, c.id))}
                >
                  <span className="color-swatch" style={{ background: c.fill, color: c.text }}>
                    {on && <Check size={12} strokeWidth={3} aria-hidden />}
                  </span>
                  {c.name}
                </button>
              );
            })}
          </div>
        </div>

        <div className="actions detail-actions">
          <select
            className="field field-sm"
            style={{ flex: 1 }}
            value=""
            disabled={others.length === 0}
            onChange={(ev) => void run(() => p.onMerge(e.id, Number(ev.target.value)))}
            title="Gộp Thực thể này vào một Thực thể khác cùng Nhãn che và cùng trạng thái Giữ lại/Che"
          >
            <option value="">{others.length ? "Gộp vào…" : "Không có Thực thể cùng Nhãn che, cùng trạng thái để gộp"}</option>
            {others.map((o) => (
              <option key={o.id} value={o.id}>
                {o.label ?? "Giữ lại"} — {o.value}
              </option>
            ))}
          </select>
          <button
            className="btn btn-danger btn-sm"
            onClick={() => p.onRemove(e.id)}
            title="Xoá Thực thể: các Lần nhắc của nó sẽ không còn bị che (Hoàn tác được)"
          >
            <Trash2 size={14} />
            Xoá
          </button>
        </div>
        {error && <p className="error-text detail-error">{error}</p>}

        <div className="detail-section">
          <span>
            {e.mention_count} Lần nhắc
            {e.needs_review > 0 && <span className="detail-review"> · {e.needs_review} chưa chắc</span>}
          </span>
          <button
            className="btn btn-sm"
            disabled={chosen.length === 0}
            onClick={() => void run(() => p.onSplit(e.id, chosen))}
            title="Chuyển các Lần nhắc đã chọn sang một Thực thể mới"
          >
            <Scissors size={14} />
            Tách{chosen.length > 0 ? ` ${chosen.length}` : ""}
          </button>
        </div>
        <ul className="list mentions" ref={listRef}>
          {groups.length <= 1
            ? order.map((i) => renderMention(i, groups[0]?.doc.start ?? 0))
            : groups.map((g) => (
                <li key={`doc${g.doc.id}`} className="mention-doc-group">
                  <div className="mention-doc-name">
                    {g.doc.name}
                    {g.doc.id === p.currentDoc ? " · đang xem" : ""}
                  </div>
                  <ul className="list mentions">{g.indices.map((i) => renderMention(i, g.doc.start))}</ul>
                </li>
              ))}
        </ul>
      </div>
    </div>
  );
}
