// Menu hiện ngay khi bôi đen chữ trên trang: thêm vào Thực thể có sẵn (giống
// chữ vừa bôi đen nhất đứng đầu), tạo Thực thể mới theo Loại, tuỳ chỉnh, hoặc
// tìm mọi chỗ giống thế này.
import { useEffect, useRef, useState } from "react";
import { Search, SlidersHorizontal } from "lucide-react";
import { TargetPicker } from "./TargetPicker";
import { TYPE_COLOR } from "./EntityList";
import type {
  EntityId,
  EntityMatch,
  EntityType,
  EntityTypeInfo,
  EntityView,
  NewEntityDetails,
  QueryKind,
  Target,
} from "./engine";

interface Props {
  /** Vị trí thả chuột (toạ độ cửa sổ). */
  at: { x: number; y: number };
  text: string;
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** Thực thể vừa dùng, gần nhất trước. */
  recent: EntityId[];
  /** Thực thể khớp gần đúng một đoạn chữ, giống nhất trước. */
  onFind(query: string, kind: QueryKind): Promise<EntityMatch[]>;
  /** Ném lỗi để hiện trong menu. */
  onAdd(target: Target, details?: NewEntityDetails): Promise<void>;
  onSearch(text: string): void;
  onClose(): void;
}

const MAX_LISTED = 8;

export function SelectionMenu(p: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const [filter, setFilter] = useState("");
  const [custom, setCustom] = useState(false);
  const [otherName, setOtherName] = useState<string | null>(null);
  const [error, setError] = useState("");
  /** Kết quả tìm gần nhất, kèm chữ đã tìm (kết quả của chữ trước vẫn hiện tới khi có kết quả mới). */
  const [found, setFound] = useState<{ key: string; matches: EntityMatch[] }>({ key: "", matches: [] });

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && p.onClose();
    const onDown = (e: MouseEvent) => !ref.current?.contains(e.target as Node) && p.onClose();
    window.addEventListener("keydown", onKey);
    window.addEventListener("mousedown", onDown);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("mousedown", onDown);
    };
  }, [p]);

  async function add(target: Target, details?: NewEntityDetails) {
    try {
      await p.onAdd(target, details);
      p.onClose();
    } catch (e) {
      setError(String(e));
    }
  }

  const value = p.text.trim().replace(/\s+/g, " ");
  const createNew = (entity_type: EntityType, details?: NewEntityDetails) =>
    void add({ New: { entity_type, value } }, details);

  // Chưa gõ lọc: tìm Thực thể giống chữ vừa bôi đen.
  const typed = filter.trim();
  const query = typed || value;
  const kind: QueryKind = typed ? "Typed" : "Selected";
  const key = `${kind}:${query}`;
  const { onFind } = p;
  useEffect(() => {
    let cancelled = false;
    const done = (matches: EntityMatch[]) => !cancelled && setFound({ key, matches });
    onFind(query, kind).then(done, () => done([]));
    return () => {
      cancelled = true;
    };
  }, [onFind, query, kind, key]);

  const recency = (id: EntityId) => {
    const i = p.recent.indexOf(id);
    return i === -1 ? Number.MAX_SAFE_INTEGER : i;
  };
  const byId = new Map(p.entities.map((e) => [e.id, e]));
  const matched = found.matches
    .filter((m) => byId.has(m.id))
    .sort((a, b) => a.rank - b.rank || recency(a.id) - recency(b.id))
    .map((m) => byId.get(m.id)!);
  // Gõ lọc thì chỉ hiện Thực thể khớp; chưa gõ thì Thực thể giống chữ bôi
  // đen trước, rồi các Thực thể vừa dùng.
  const rest = typed
    ? []
    : p.entities.filter((e) => !matched.includes(e)).sort((a, b) => recency(a.id) - recency(b.id));
  const listed = [...matched, ...rest].slice(0, MAX_LISTED);

  // Giữ menu trong cửa sổ (rộng 300, cao tối đa 460: xem `.popover`).
  const left = Math.min(p.at.x, window.innerWidth - 308);
  const top = Math.min(p.at.y + 8, window.innerHeight - 468);

  return (
    <div ref={ref} className="popover" style={{ left: Math.max(left, 4), top: Math.max(top, 4) }} role="dialog" aria-label="Che đoạn chữ đã bôi đen">
      <div className="muted" style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }} title={value}>
        “{value}”
      </div>

      {p.entities.length > 0 && (
        <div>
          <div className="menu-label" style={{ padding: "0 2px 4px" }}>
            Thêm vào
          </div>
          <input
            className="field"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder="Lọc Thực thể (không dấu, viết tắt được)…"
            title="Khớp Nhãn hoặc Giá trị gốc: không dấu, sai một ký tự, đầu từ (ng v hung), chữ cái đầu (nvh)"
            style={{ width: "100%", height: 28, marginBottom: 4 }}
          />
          {typed && found.key === key && listed.length === 0 && <p className="hint" style={{ padding: "4px" }}>Không có Thực thể nào khớp</p>}
          {listed.map((e) => (
            <button key={e.id} className="menu-item" onClick={() => void add({ Existing: e.id })}>
              <span className="type-dot" style={{ background: TYPE_COLOR[e.entity_type] }} />
              <b style={{ flex: "none" }}>{e.label ?? "Giữ lại"}</b>
              <span className="entity-value">{e.value}</span>
            </button>
          ))}
        </div>
      )}

      <div>
        <div className="menu-label" style={{ padding: "0 2px 4px" }}>
          Thực thể mới
        </div>
        <div className="actions" style={{ gap: 4 }}>
          {p.entityTypes.map((t) => (
            <button
              key={t.id}
              className="btn btn-sm"
              onClick={() => (t.id === "Other" ? setOtherName("") : createNew(t.id))}
            >
              <span className="type-dot" style={{ background: TYPE_COLOR[t.id] }} />
              {t.id === "Other" ? `${t.name}…` : t.name}
            </button>
          ))}
        </div>
        {otherName !== null && (
          <input
            className="field"
            autoFocus
            value={otherName}
            onChange={(e) => setOtherName(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && otherName.trim() && createNew("Other", { category: otherName.trim() })}
            placeholder="Tên loại, rồi Enter (ví dụ: Trường học)"
            style={{ width: "100%", marginTop: 6 }}
          />
        )}
      </div>

      <div className="menu-sep" />
      <button className="menu-item" onClick={() => setCustom((c) => !c)} aria-expanded={custom}>
        <SlidersHorizontal size={16} />
        Tuỳ chỉnh (Nhãn riêng, Giá trị gốc)…
      </button>
      {custom && (
        <TargetPicker
          entityTypes={p.entityTypes}
          entities={p.entities}
          suggestedValue={value}
          submitLabel="Gắn"
          onPick={(target, details) => add(target, details)}
        />
      )}
      <button
        className="menu-item"
        onClick={() => {
          p.onSearch(value);
          p.onClose();
        }}
      >
        <Search size={16} />
        Tìm mọi chỗ giống thế này
      </button>

      {error && <p className="error-text">{error}</p>}
    </div>
  );
}
