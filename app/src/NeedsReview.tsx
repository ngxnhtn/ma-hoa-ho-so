// Duyệt các chỗ Chưa chắc: dải cảnh báo dưới thanh công cụ mở hộp thoại duyệt,
// câu hỏi "là ai?" cho từng chỗ (cũng dùng ở màn chi tiết Thực thể), và chế độ
// hỏi lần lượt từng câu trong hộp thoại (phím 1–9 để chọn, chọn xong sang câu sau).
import { useEffect, useRef } from "react";
import { CircleCheck, ChevronRight, TriangleAlert, X } from "lucide-react";
import type { CaseView, EntityId, EntityView, MentionRef, MentionView } from "./engine";
import { LabelChip } from "./LabelChip";

/** Dải cảnh báo dưới thanh công cụ khi còn chỗ Chưa chắc: cả dải là một nút mở hộp duyệt. */
export function NeedsReviewRibbon({ count, onStart }: { count: number; onStart(): void }) {
  return (
    <button
      type="button"
      className="review-ribbon"
      onClick={onStart}
      aria-label={`${count} chỗ chưa chắc là của ai. Bấm để bắt đầu duyệt`}
    >
      <TriangleAlert size={16} className="review-ribbon-icon" aria-hidden />
      <span className="review-ribbon-text">
        <b>{count} chỗ chưa chắc là của ai</b>
        <span>Phần mềm đang tạm đoán nên có thể sai Tên nhãn. Bấm để duyệt từng chỗ.</span>
      </span>
      <span className="btn btn-warn btn-sm" aria-hidden>
        Duyệt {count} chỗ
        <ChevronRight size={14} />
      </span>
    </button>
  );
}

/** Một lựa chọn trả lời "là ai?". */
interface Option {
  choice: Choice;
  name: string;
  /** Thực thể có sẵn (hiện Tên nhãn). */
  entity?: EntityView;
  note?: string;
  danger?: boolean;
}

function options(item: NeedsReviewItem, entities: EntityView[]): Option[] {
  const { owner, mention } = item;
  const owners = mention.possible_owners
    .map((id) => entities.find((e) => e.id === id))
    .filter((e): e is EntityView => e !== undefined);
  return [
    ...owners.map((e) => ({
      choice: { owner: e.id },
      name: e.value,
      entity: e,
      note: e.id === owner.id ? "đang tạm gán" : undefined,
    })),
    {
      choice: "new" as const,
      name: owner.entity_type === "Person" ? "Người khác" : "Thực thể khác",
      note: "tạo Thực thể mới",
    },
    { choice: "remove" as const, name: "Không che chỗ này", danger: true },
  ];
}

/**
 * Câu hỏi "là ai?" cho một chỗ Chưa chắc. `full`: có tiêu đề, ngữ cảnh và số phím
 * tắt (chế độ hỏi lần lượt); không thì chỉ các nút (ở màn chi tiết, ngữ cảnh đã có).
 */
export function NeedsReviewQuestion({
  item,
  entities,
  full,
  onChoose,
  docStart = 0,
}: {
  item: NeedsReviewItem;
  entities: EntityView[];
  full: boolean;
  onChoose(at: MentionRef, choice: Choice): void;
  /** Trang đầu của Tài liệu đang xem, tính theo Hồ sơ: hiển thị số trang theo Tài liệu. */
  docStart?: number;
}) {
  const m = item.mention;
  return (
    <div className={`question${full ? " question-full" : ""}`}>
      {full ? (
        <>
          <p className="question-title">
            “{m.text}” ở trang {m.page + 1 - docStart} là ai?
          </p>
          <p className="question-context">
            {m.before && "…"}
            {m.before}
            <mark className="mention-mark uncertain">{m.text}</mark>
            {m.after}
            {m.after.includes(" ") && "…"}
          </p>
          <p className="hint question-why">
            {m.possible_owners.length > 1 && `${m.possible_owners.length} Thực thể có thể là chữ này. `}
            Phần mềm đang tạm gán cho <b>{item.owner.value}</b>, được nhắc gần nhất phía trước.
          </p>
        </>
      ) : (
        <p className="question-short">Chưa chắc là của ai. Chọn:</p>
      )}
      <div className="choices" role="group" aria-label={`“${m.text}” là ai`}>
        {options(item, entities).map((o, k) => (
          <button
            key={typeof o.choice === "string" ? o.choice : o.choice.owner}
            className={`choice${o.danger ? " choice-danger" : ""}`}
            onClick={() => onChoose(item.at, o.choice)}
          >
            {full && <span className="kbd">{k + 1}</span>}
            <span className="choice-name">{o.name}</span>
            {o.note && <span className="choice-note">{o.note}</span>}
            {o.entity && <LabelChip entity={o.entity} />}
          </button>
        ))}
      </div>
    </div>
  );
}

/**
 * Chế độ hỏi lần lượt: một câu mỗi lúc, theo thứ tự trên trang. `index` vượt quá
 * danh sách: hết câu (còn chỗ để sau thì mời duyệt lại).
 */
export function NeedsReviewWizard({
  items,
  index,
  entities,
  active,
  onChoose,
  onSkip,
  onRestart,
  onExit,
  docStart = 0,
}: {
  items: NeedsReviewItem[];
  index: number;
  entities: EntityView[];
  /** Tab đang xem: chỉ tab này nhận phím tắt. */
  active: boolean;
  onChoose(at: MentionRef, choice: Choice): void;
  onSkip(): void;
  onRestart(): void;
  onExit(): void;
  /** Trang đầu của Tài liệu đang xem, tính theo Hồ sơ: hiển thị số trang theo Tài liệu. */
  docStart?: number;
}) {
  const item = items[index] ?? null;
  /** Số chỗ lúc bắt đầu hỏi (hoặc nhiều nhất từ đó): thanh tiến độ tính trên số này. */
  const total = useRef(items.length);
  total.current = Math.max(total.current, items.length);

  useEffect(() => {
    if (!active) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      // Hộp duyệt của chính chế độ này không chặn phím; menu, hộp thoại khác hay
      // popover đang mở thì nhường phím cho chúng.
      if (document.querySelector(".menu, .popover, .dialog:not(.review-dialog)")) return;
      const t = e.target;
      if (t instanceof HTMLInputElement || t instanceof HTMLSelectElement || t instanceof HTMLTextAreaElement) return;
      if (e.key === "Escape") return onExit();
      if (!item) return;
      const n = Number(e.key);
      const list = options(item, entities);
      if (Number.isInteger(n) && n >= 1 && n <= list.length) {
        e.preventDefault();
        onChoose(item.at, list[n - 1].choice);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [active, item, entities, onChoose, onExit]);

  return (
    <div className="review-mode">
      <div className="detail-nav">
        {item ? (
          <span className="review-title">
            <TriangleAlert size={14} />
            Chưa chắc · còn {items.length} chỗ
          </span>
        ) : (
          <span className="review-title review-title-done">Chỗ chưa chắc</span>
        )}
        {item && (
          <button className="btn btn-ghost btn-sm" onClick={onSkip} title="Để sau, sang câu tiếp theo">
            Để sau
            <ChevronRight size={14} />
          </button>
        )}
        <button className="btn btn-ghost btn-icon btn-sm" onClick={onExit} title="Về danh sách (Esc)" aria-label="Về danh sách">
          <X size={16} />
        </button>
      </div>
      <div className="detail-scroll">
        {item ? (
          <>
            <div className="review-progress" aria-hidden>
              <span style={{ width: `${((total.current - items.length) / total.current) * 100}%` }} />
            </div>
            <NeedsReviewQuestion item={item} entities={entities} full onChoose={onChoose} docStart={docStart} />
            <p className="hint review-keys">
              Bấm số <span className="kbd">1</span>–<span className="kbd">{options(item, entities).length}</span> để chọn
              nhanh. Mỗi lựa chọn Hoàn tác được.
            </p>
          </>
        ) : items.length === 0 ? (
          <div className="review-done">
            <CircleCheck size={32} strokeWidth={1.5} />
            <p>
              <b>Đã duyệt xong.</b> Không còn chỗ nào chưa chắc.
            </p>
            <button className="btn btn-primary btn-sm" onClick={onExit}>
              Về danh sách
            </button>
          </div>
        ) : (
          <div className="review-done">
            <TriangleAlert size={32} strokeWidth={1.5} className="review-done-warn" />
            <p>
              Còn <b>{items.length} chỗ</b> để sau, vẫn chưa chắc là của ai.
            </p>
            <div className="actions" style={{ justifyContent: "center" }}>
              <button className="btn btn-warn btn-sm" onClick={onRestart}>
                Duyệt lại từ đầu
              </button>
              <button className="btn btn-sm" onClick={onExit}>
                Về danh sách
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

// ---- Dữ liệu chỗ Chưa chắc (dùng chung cho danh sách, wizard, đếm) ----
// Chỗ Chưa chắc: Lần nhắc có thể là của nhiều Thực thể, phần mềm tạm gán cho
// Thực thể được nhắc gần nhất phía trước. Người dùng chọn nó là của ai.

/** Một chỗ Chưa chắc: Lần nhắc và Thực thể đang tạm giữ nó. */
export interface NeedsReviewItem {
  at: MentionRef;
  owner: EntityView;
  mention: MentionView;
}

/** Câu trả lời cho "là ai?": một Thực thể có sẵn, một Thực thể mới, hay không che chỗ này. */
export type Choice = { owner: EntityId } | "new" | "remove";

/** Khoá so một Lần nhắc (cho Set, Map). */
export const mentionKey = (at: MentionRef) => `${at.entity}:${at.index}`;

/** Đếm Lần nhắc Chưa chắc của các Thực thể. */
export function needsReviewCount(entities: EntityView[]): number {
  return entities.reduce((n, e) => n + e.needs_review, 0);
}

/** Các chỗ Chưa chắc theo thứ tự trên trang (trang, rồi từ trên xuống, trái sang phải). */
export function needsReviewItems(view: CaseView): NeedsReviewItem[] {
  const where = new Map<string, { page: number; y: number; x: number }>();
  for (const r of [...view.regions, ...view.kept_regions]) {
    if (!r.mention) continue;
    const key = mentionKey(r.mention);
    if (!where.has(key)) where.set(key, { page: r.region.page, y: r.region.y, x: r.region.x });
  }
  const items = view.entities.flatMap((owner) =>
    owner.mentions.flatMap((mention, index) =>
      mention.needs_review ? [{ at: { entity: owner.id, index }, owner, mention }] : [],
    ),
  );
  const place = (i: NeedsReviewItem) => where.get(mentionKey(i.at)) ?? { page: i.mention.page, y: 0, x: 0 };
  return items.sort((a, b) => {
    const [p, q] = [place(a), place(b)];
    // Cùng dòng (lệch dưới nửa cỡ chữ) thì xếp trái sang phải.
    return p.page - q.page || (Math.abs(p.y - q.y) > 4 ? p.y - q.y : p.x - q.x);
  });
}
