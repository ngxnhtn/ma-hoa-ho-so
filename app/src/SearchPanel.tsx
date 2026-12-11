// Tìm để che hàng loạt: tìm, chọn/bỏ từng kết quả, gắn vào một Thực thể có sẵn hoặc mới.
import { useEffect, useState } from "react";
import { Search } from "lucide-react";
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
  request: SearchRequest | null;
  onGoTo(page: number): void;
}

export function SearchPanel(p: Props) {
  const [query, setQuery] = useState("");
  const [options, setOptions] = useState<SearchOptions>({ ignore_diacritics: false, ocr_tolerant: false });
  const [results, setResults] = useState<SearchResult[]>([]);
  const [chosen, setChosen] = useState<Set<number>>(new Set());
  const [searched, setSearched] = useState("");
  const [message, setMessage] = useState("");

  async function runSearch(text = query, opts = options) {
    if (!text.trim()) return;
    const found = await p.onSearch(text, opts);
    show(found);
    // Mặc định chọn mọi kết quả chưa thuộc Thực thể nào: che thừa thì bỏ được, sót mới nguy hiểm.
    setChosen(new Set(freeIndices(found)));
    setSearched(text.trim());
    setMessage(found.length ? "" : "Không tìm thấy.");
  }

  useEffect(() => {
    if (!p.request) return;
    setQuery(p.request.text);
    const opts = p.request.ignoreDiacritics ? { ...options, ignore_diacritics: true } : options;
    setOptions(opts);
    void runSearch(p.request.text, opts);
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
    <section style={{ display: "flex", flexDirection: "column", gap: 10, paddingTop: 4 }}>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          void runSearch();
        }}
        style={{ display: "flex", gap: 6 }}
      >
        <input
          className="field"
          type="search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={p.caseReady ? "Họ tên, địa chỉ, số giấy tờ…" : "Chờ OCR xong…"}
          disabled={!p.caseReady}
          aria-label="Chữ cần tìm"
          style={{ flex: 1 }}
        />
        <button className="btn btn-primary" type="submit" disabled={!p.caseReady || !query.trim()}>
          <Search size={16} />
          Tìm
        </button>
      </form>
      <div className="actions" style={{ gap: 14 }}>
        <label className="check" title="“Thanh” khớp cả “Thành”; “d” khớp “đ”">
          <input
            type="checkbox"
            checked={options.ignore_diacritics}
            onChange={(e) => setOptions({ ...options, ignore_diacritics: e.target.checked })}
          />
          Bỏ qua dấu
        </label>
        <label className="check" title="Coi I/l/1, 0/o là như nhau và cho phép sai vài ký tự">
          <input
            type="checkbox"
            checked={options.ocr_tolerant}
            onChange={(e) => setOptions({ ...options, ocr_tolerant: e.target.checked })}
          />
          Chịu lỗi OCR
        </label>
      </div>

      {results.length > 0 && (
        <>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
            <span className="hint">
              {results.length} kết quả · đã chọn {chosen.size}
            </span>
            <span className="actions" style={{ gap: 2 }}>
              <button className="btn btn-ghost btn-sm" onClick={() => setChosen(new Set(free))}>
                Chọn hết
              </button>
              <button className="btn btn-ghost btn-sm" onClick={() => setChosen(new Set())}>
                Bỏ hết
              </button>
            </span>
          </div>
          <ul className="list card" style={{ maxHeight: 260, overflow: "auto", padding: 4 }}>
            {results.map((r, i) => (
              <li key={i} className={`mention-row${r.taken_by === null ? "" : " faint"}`}>
                <input
                  type="checkbox"
                  checked={chosen.has(i)}
                  disabled={r.taken_by !== null}
                  onChange={() => toggle(i)}
                  aria-label={`Chọn kết quả ${i + 1}`}
                />
                <span
                  className="mention-text"
                  role="link"
                  tabIndex={0}
                  onClick={() => p.onGoTo(firstPage(r))}
                  onKeyDown={(e) => e.key === "Enter" && p.onGoTo(firstPage(r))}
                  title="Xem trên trang"
                >
                  {r.mention.text}
                  {r.taken_by !== null && <em className="hint"> · đã thuộc {labelOf(r.taken_by)}</em>}
                </span>
                <span className="page-ref">tr. {firstPage(r) + 1}</span>
              </li>
            ))}
          </ul>
          <div className="card card-muted">
            <TargetPicker
              entityTypes={p.entityTypes}
              entities={p.entities}
              suggestedValue={searched}
              submitLabel={`Che ${chosen.size} kết quả đã chọn`}
              disabled={chosen.size === 0}
              onPick={apply}
            />
          </div>
        </>
      )}
      {message && <p className="hint">{message}</p>}
      {results.length === 0 && !message && (
        <p className="hint">
          Tìm một chữ để che mọi chỗ xuất hiện cùng lúc. Kết quả được tô trên trang; bỏ chọn những chỗ không cần che.
        </p>
      )}
    </section>
  );
}

/** Yêu cầu tìm chữ `text`; `ignoreDiacritics`: bật Bỏ qua dấu (chữ lọc gõ không dấu). */
export interface SearchRequest {
  text: string;
  nonce: number;
  ignoreDiacritics?: boolean;
}

/** Chỉ số các kết quả chưa thuộc Thực thể nào. */
function freeIndices(results: SearchResult[]): number[] {
  return results.flatMap((r, i) => (r.taken_by === null ? [i] : []));
}

function firstPage(r: SearchResult): number {
  return r.mention.regions[0]?.page ?? 0;
}
