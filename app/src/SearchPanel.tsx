// Tìm để che hàng loạt: tìm, chọn/bỏ từng kết quả, gắn vào một Thực thể có sẵn hoặc mới.
import { useState } from "react";
import type {
  EntityId,
  EntityType,
  EntityTypeInfo,
  EntityView,
  Mention,
  SearchOptions,
  SearchResult,
  Target,
} from "./engine";

interface Props {
  enabled: boolean;
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  onSearch(query: string, options: SearchOptions): Promise<SearchResult[]>;
  onApply(target: Target, mentions: Mention[]): Promise<void>;
  /** Kết quả đang hiển thị (để tô trên trang) và bấm vào một kết quả. */
  onResults(results: SearchResult[]): void;
  onGoTo(page: number): void;
}

export function SearchPanel(p: Props) {
  const [query, setQuery] = useState("");
  const [options, setOptions] = useState<SearchOptions>({ ignore_diacritics: false, ocr_tolerant: false });
  const [results, setResults] = useState<SearchResult[]>([]);
  const [chosen, setChosen] = useState<Set<number>>(new Set());
  const [targetKind, setTargetKind] = useState<"new" | "existing">("new");
  const [entityType, setEntityType] = useState<EntityType>("Person");
  const [value, setValue] = useState("");
  const [existing, setExisting] = useState<EntityId | null>(null);
  const [message, setMessage] = useState("");

  async function runSearch() {
    if (!query.trim()) return;
    const found = await p.onSearch(query, options);
    show(found);
    // Mặc định chọn mọi kết quả chưa thuộc Thực thể nào: che thừa thì bỏ được, sót mới nguy hiểm.
    setChosen(new Set(freeIndices(found)));
    setValue(query.trim());
    setMessage(found.length ? "" : "Không tìm thấy.");
  }

  async function apply() {
    const mentions = results.filter((_, i) => chosen.has(i)).map((r) => r.mention);
    if (mentions.length === 0) return;
    let target: Target;
    if (targetKind === "new") {
      if (!value.trim()) return setMessage("Nhập giá trị gốc của Thực thể.");
      target = { New: { entity_type: entityType, value: value.trim() } };
    } else {
      if (existing === null) return setMessage("Chọn một Thực thể.");
      target = { Existing: existing };
    }
    try {
      await p.onApply(target, mentions);
    } catch (e) {
      return setMessage(`Không che được: ${e}`);
    }
    setMessage(`Đã che ${mentions.length} Lần nhắc.`);
    show([]);
    setChosen(new Set());
  }

  function show(found: SearchResult[]) {
    setResults(found);
    p.onResults(found);
  }

  const toggle = (i: number) =>
    setChosen((s) => {
      const n = new Set(s);
      if (n.has(i)) n.delete(i);
      else n.add(i);
      return n;
    });
  const labelOf = (id: EntityId | null) => p.entities.find((e) => e.id === id)?.label ?? "Thực thể khác";
  const free = freeIndices(results);

  return (
    <section style={{ display: "flex", flexDirection: "column", gap: 6 }}>
      <h3 style={{ margin: 0, fontSize: 15 }}>Tìm để che</h3>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          void runSearch();
        }}
        style={{ display: "flex", gap: 4 }}
      >
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={p.enabled ? "Ví dụ: Khuất Văn Thanh" : "Đang OCR…"}
          disabled={!p.enabled}
          style={{ flex: 1 }}
        />
        <button type="submit" disabled={!p.enabled}>
          Tìm
        </button>
      </form>
      <label>
        <input
          type="checkbox"
          checked={options.ignore_diacritics}
          onChange={(e) => setOptions({ ...options, ignore_diacritics: e.target.checked })}
        />{" "}
        Bỏ qua dấu
      </label>
      <label>
        <input
          type="checkbox"
          checked={options.ocr_tolerant}
          onChange={(e) => setOptions({ ...options, ocr_tolerant: e.target.checked })}
        />{" "}
        Chịu lỗi OCR
      </label>

      {results.length > 0 && (
        <>
          <div style={{ display: "flex", justifyContent: "space-between", fontSize: 13 }}>
            <span>
              {results.length} kết quả, chọn {chosen.size}
            </span>
            <span>
              <button onClick={() => setChosen(new Set(free))}>Chọn hết</button>{" "}
              <button onClick={() => setChosen(new Set())}>Bỏ hết</button>
            </span>
          </div>
          <ul style={{ listStyle: "none", margin: 0, padding: 0, maxHeight: 220, overflow: "auto", fontSize: 13 }}>
            {results.map((r, i) => (
              <li key={i} style={{ display: "flex", gap: 4, alignItems: "baseline", color: r.taken_by === null ? undefined : "#999" }}>
                <input type="checkbox" checked={chosen.has(i)} disabled={r.taken_by !== null} onChange={() => toggle(i)} />
                <a href="#" onClick={(e) => (e.preventDefault(), p.onGoTo(firstPage(r)))}>
                  Tr. {firstPage(r) + 1}
                </a>
                <span>{r.mention.text}</span>
                {r.taken_by !== null && <em>(đã thuộc {labelOf(r.taken_by)})</em>}
              </li>
            ))}
          </ul>
          <fieldset style={{ display: "flex", flexDirection: "column", gap: 4, fontSize: 13 }}>
            <legend>Gắn vào</legend>
            <label>
              <input type="radio" checked={targetKind === "new"} onChange={() => setTargetKind("new")} /> Thực thể mới
            </label>
            {targetKind === "new" && (
              <div style={{ display: "flex", gap: 4 }}>
                <select value={entityType} onChange={(e) => setEntityType(e.target.value as EntityType)}>
                  {p.entityTypes.map((t) => (
                    <option key={t.id} value={t.id}>
                      {t.name}
                    </option>
                  ))}
                </select>
                <input value={value} onChange={(e) => setValue(e.target.value)} title="Giá trị gốc" style={{ flex: 1 }} />
              </div>
            )}
            <label>
              <input
                type="radio"
                checked={targetKind === "existing"}
                disabled={p.entities.length === 0}
                onChange={() => setTargetKind("existing")}
              />{" "}
              Thực thể có sẵn
            </label>
            {targetKind === "existing" && (
              <select value={existing ?? ""} onChange={(e) => setExisting(Number(e.target.value))}>
                <option value="" disabled>
                  Chọn…
                </option>
                {p.entities.map((e) => (
                  <option key={e.id} value={e.id}>
                    {e.label} — {e.value}
                  </option>
                ))}
              </select>
            )}
            <button onClick={() => void apply()} disabled={chosen.size === 0}>
              Che {chosen.size} kết quả đã chọn
            </button>
          </fieldset>
        </>
      )}
      {message && <div style={{ fontSize: 13, color: "#555" }}>{message}</div>}
    </section>
  );
}

/** Chỉ số các kết quả chưa thuộc Thực thể nào. */
function freeIndices(results: SearchResult[]): number[] {
  return results.flatMap((r, i) => (r.taken_by === null ? [i] : []));
}

function firstPage(r: SearchResult): number {
  return r.mention.regions[0]?.page ?? 0;
}
