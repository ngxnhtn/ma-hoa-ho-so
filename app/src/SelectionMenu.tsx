// Menu hiện ngay khi bôi đen chữ trên trang: thêm vào Thực thể có sẵn, tạo
// Thực thể mới theo Loại, tuỳ chỉnh, hoặc tìm mọi chỗ giống thế này.
import { useEffect, useRef, useState } from "react";
import { TargetPicker } from "./TargetPicker";
import type { EntityId, EntityType, EntityTypeInfo, EntityView, NewEntityDetails, Target } from "./engine";

interface Props {
  /** Vị trí thả chuột (toạ độ cửa sổ). */
  at: { x: number; y: number };
  text: string;
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** Thực thể vừa dùng, gần nhất trước. */
  recent: EntityId[];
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

  const rank = (id: EntityId) => {
    const i = p.recent.indexOf(id);
    return i === -1 ? Number.MAX_SAFE_INTEGER : i;
  };
  const q = filter.trim().toLowerCase();
  const listed = [...p.entities]
    .sort((a, b) => rank(a.id) - rank(b.id))
    .filter((e) => !q || `${e.label ?? ""} ${e.value}`.toLowerCase().includes(q))
    .slice(0, MAX_LISTED);

  // Giữ menu trong cửa sổ.
  const left = Math.min(p.at.x, window.innerWidth - 300);
  const top = Math.min(p.at.y + 8, window.innerHeight - 420);

  return (
    <div
      ref={ref}
      style={{
        position: "fixed",
        left: Math.max(left, 4),
        top: Math.max(top, 4),
        width: 290,
        maxHeight: 460,
        overflow: "auto",
        background: "white",
        border: "1px solid #ccc",
        borderRadius: 6,
        boxShadow: "0 4px 16px rgba(0,0,0,.2)",
        padding: 8,
        fontSize: 13,
        zIndex: 100,
        display: "flex",
        flexDirection: "column",
        gap: 6,
      }}
    >
      <div style={{ color: "#555", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }} title={value}>
        “{value}”
      </div>

      {p.entities.length > 0 && (
        <div>
          <div style={{ fontWeight: 600 }}>Thêm vào</div>
          {p.entities.length > MAX_LISTED && (
            <input
              autoFocus
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder="Lọc Thực thể…"
              style={{ width: "100%", boxSizing: "border-box" }}
            />
          )}
          {listed.map((e) => (
            <button key={e.id} onClick={() => void add({ Existing: e.id })} style={menuItem}>
              <b>{e.label ?? "Giữ lại"}</b> — {e.value}
            </button>
          ))}
        </div>
      )}

      <div>
        <div style={{ fontWeight: 600 }}>Tạo mới</div>
        <div style={{ display: "flex", flexWrap: "wrap", gap: 4 }}>
          {p.entityTypes.map((t) =>
            t.id === "Other" ? (
              <button key={t.id} onClick={() => setOtherName("")}>
                {t.name}…
              </button>
            ) : (
              <button key={t.id} onClick={() => createNew(t.id)}>
                {t.name}
              </button>
            ),
          )}
        </div>
        {otherName !== null && (
          <input
            autoFocus
            value={otherName}
            onChange={(e) => setOtherName(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && otherName.trim() && createNew("Other", { category: otherName.trim() })}
            placeholder="Tên loại, rồi Enter (ví dụ: Trường học)"
            style={{ width: "100%", boxSizing: "border-box", marginTop: 4 }}
          />
        )}
      </div>

      <button onClick={() => setCustom((c) => !c)} style={menuItem}>
        Tuỳ chỉnh…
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
        onClick={() => {
          p.onSearch(value);
          p.onClose();
        }}
        style={menuItem}
      >
        Tìm mọi chỗ giống thế này
      </button>

      {error && <div style={{ color: "#b91c1c" }}>{error}</div>}
    </div>
  );
}

const menuItem: React.CSSProperties = {
  display: "block",
  width: "100%",
  textAlign: "left",
  background: "none",
  border: "none",
  padding: "3px 4px",
  cursor: "pointer",
  whiteSpace: "nowrap",
  overflow: "hidden",
  textOverflow: "ellipsis",
};
