// Tìm để che hàng loạt: tìm, chọn/bỏ từng kết quả, gắn vào một Thực thể có sẵn hoặc mới.
import { useEffect, useState } from "react";
import { TargetPicker } from "./TargetPicker";
import type {
  EntityId,
  EntityTypeInfo,
  EntityView,
  Mention,
  NewEntityDetails,
  SearchOptions,
  SearchResult,
  Target,
} from "./engine";

interface Props {
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  onSearch(query: string, options: SearchOptions): Promise<SearchResult[]>;
  /** `declined`: kết quả chưa thuộc Thực thể nào mà người dùng đã bỏ chọn. */
  onApply(target: Target, mentions: Mention[], details?: NewEntityDetails, declined?: Mention[]): Promise<void>;
  /** Kết quả đang hiển thị (để tô trên trang) và bấm vào một kết quả. */
  onResults(results: SearchResult[]): void;
  /** Yêu cầu tìm từ nơi khác (ví dụ "Tìm mọi chỗ giống thế này" khi bôi đen). */
  request: { text: string; nonce: number } | null;
  onGoTo(page: number): void;
}

export function SearchPanel(p: Props) {
  const [query, setQuery] = useState("");
  const [options, setOptions] = useState<SearchOptions>({ ignore_diacritics: false, ocr_tolerant: false });
  const [results, setResults] = useState<SearchResult[]>([]);
  const [chosen, setChosen] = useState<Set<number>>(new Set());
  const [searched, setSearched] = useState("");
  const [message, setMessage] = useState("");

  async function runSearch(text = query) {
    if (!text.trim()) return;
    const found = await p.onSearch(text, options);
    show(found);
    // Mặc định chọn mọi kết quả chưa thuộc Thực thể nào: che thừa thì bỏ được, sót mới nguy hiểm.
    setChosen(new Set(freeIndices(found)));
    setSearched(text.trim());
    setMessage(found.length ? "" : "Không tìm thấy.");
  }

  useEffect(() => {
    if (!p.request) return;
    setQuery(p.request.text);
    void runSearch(p.request.text);
    // Chỉ chạy khi có yêu cầu mới (nonce đổi), không chạy lại khi gõ.
  }, [p.request?.nonce]);

  async function apply(target: Target, details?: NewEntityDetails) {
    const mentions = results.filter((_, i) => chosen.has(i)).map((r) => r.mention);
    if (mentions.length === 0) return;
    const declined = results.filter((r, i) => !chosen.has(i) && r.taken_by === null).map((r) => r.mention);
    await p.onApply(target, mentions, details, declined);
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
  const labelOf = (id: EntityId | null) => {
    const e = p.entities.find((x) => x.id === id);
    return e ? (e.label ?? `${e.value} (Giữ lại)`) : "Thực thể khác";
  };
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
          placeholder={p.caseReady ? "Ví dụ: Khuất Văn Thanh" : "Đang OCR…"}
          disabled={!p.caseReady}
          style={{ flex: 1 }}
        />
        <button type="submit" disabled={!p.caseReady}>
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
          <TargetPicker
            entityTypes={p.entityTypes}
            entities={p.entities}
            suggestedValue={searched}
            submitLabel={`Che ${chosen.size} kết quả đã chọn`}
            disabled={chosen.size === 0}
            onPick={apply}
          />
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
