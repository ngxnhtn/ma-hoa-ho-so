import { useCallback, useEffect, useRef, useState } from "react";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { PageCanvas, type EditableRegion } from "./PageCanvas";
import { SearchPanel } from "./SearchPanel";
import { EntityList } from "./EntityList";
import { SelectionPanel } from "./SelectionPanel";
import { GroundTruthPanel } from "./GroundTruthPanel";
import { PageImages } from "./pageImages";
import {
  addMentions,
  addRegion,
  caseView,
  defaultOutputPath,
  entityTypes as fetchEntityTypes,
  exportRedacted,
  onOcrEvents,
  openDocument,
  removeEntity,
  removeMention,
  onExportProgress,
  setCustomLabel,
  setKept,
  search,
  type CaseView,
  type EntityTypeInfo,
  type MentionRef,
  type NewEntityDetails,
  type Target,
  type PageInfo,
  type SearchResult,
} from "./engine";

/** Độ phân giải ảnh hiển thị; Bản đã che luôn xuất ở độ phân giải gốc. */
const VIEW_DPI = 144;

type Ocr =
  | { state: "idle" }
  | { state: "running"; done: number; total: number }
  | { state: "done" }
  | { state: "failed"; error: string };

const EMPTY_CASE: CaseView = { entities: [], regions: [], kept_regions: [] };
const SUGGEST_KEY = "tu-de-xuat-khi-mo";

export function App() {
  const [path, setPath] = useState<string | null>(null);
  const [pages, setPages] = useState<PageInfo[]>([]);
  const [page, setPage] = useState(0);
  const [zoom, setZoom] = useState(1);
  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const images = useRef(new PageImages(VIEW_DPI));
  /** Tiến độ xuất Bản đã che; `null` khi không xuất. */
  const [exporting, setExporting] = useState<{ done: number; total: number } | null>(null);
  const [regions, setRegions] = useState<EditableRegion[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [selectedMention, setSelectedMention] = useState<MentionRef | null>(null);
  const [status, setStatus] = useState("");
  const [ocr, setOcr] = useState<Ocr>({ state: "idle" });
  const [caseState, setCaseState] = useState<CaseView>(EMPTY_CASE);
  /** Có thay đổi chưa lưu (chưa xuất Bản đã che hay lưu dữ liệu chuẩn). */
  const [dirty, setDirty] = useState(false);
  const [results, setResults] = useState<SearchResult[]>([]);
  const [types, setTypes] = useState<EntityTypeInfo[]>([]);
  /** Tự biến Đề xuất thành Thực thể khi mở Tài liệu (tắt khi đánh dấu Dữ liệu chuẩn). */
  const [autoSuggest, setAutoSuggest] = useState(() => localStorage.getItem(SUGGEST_KEY) !== "off");
  const generation = useRef(0);
  /**
   * Trạng thái OCR mới nhất theo từng lượt mở Tài liệu. Sự kiện có thể đến
   * trước khi `openDocument` trả về số lượt, nên phải giữ lại để áp dụng sau.
   */
  const ocrByGeneration = useRef(new Map<number, Ocr>());

  /**
   * Hồ sơ vừa đổi: chỉ số Lần nhắc đang chọn có thể đã trỏ sang Lần nhắc khác,
   * nên bỏ chọn.
   */
  const setCase = useCallback((v: CaseView, changed = true) => {
    setCaseState(v);
    setSelectedMention(null);
    if (changed) setDirty(true);
  }, []);

  const applyOcr = useCallback((g: number, next: Ocr) => {
    ocrByGeneration.current.set(g, next);
    if (g !== generation.current) return;
    setOcr(next);
    if (next.state === "done") void caseView().then((v) => setCase(v, false));
  }, [setCase]);

  useEffect(() => {
    void fetchEntityTypes().then(setTypes);
    const unlisten = onOcrEvents(
      (p) => {
        const known = ocrByGeneration.current.get(p.generation);
        // Sự kiện tiến độ đến muộn không được đè trạng thái đã xong.
        if (known && known.state !== "running") return;
        applyOcr(p.generation, { state: "running", done: p.done, total: p.total });
      },
      (f) => applyOcr(f.generation, f.error ? { state: "failed", error: f.error } : { state: "done" }),
    );
    return () => void unlisten.then((u) => u());
  }, [applyOcr]);

  useEffect(() => {
    if (!path || pages.length === 0) return setImageUrl(null);
    const cache = images.current;
    const neighbours = [page + 1, page - 1].filter((p) => p >= 0 && p < pages.length);
    const ready = cache.peek(page);
    if (ready) {
      setImageUrl(ready);
      cache.prefetch(neighbours);
      return;
    }
    setImageUrl(null);
    let cancelled = false;
    cache
      .get(page)
      .then((u) => {
        if (!cancelled) setImageUrl(u);
        cache.prefetch(neighbours);
      })
      .catch((e) => setStatus(`Lỗi hiển thị trang: ${e}`));
    return () => {
      cancelled = true;
    };
  }, [path, pages, page]);

  useEffect(() => {
    const unlisten = onExportProgress((p) => setExporting(p));
    return () => void unlisten.then((u) => u());
  }, []);

  const goToPage = useCallback(
    (delta: number) => setPage((p) => Math.min(Math.max(p + delta, 0), pages.length - 1)),
    [pages.length],
  );

  const deleteSelected = useCallback(() => {
    setRegions((rs) => rs.filter((r) => r.id !== selectedId));
    setSelectedId(null);
  }, [selectedId]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
      if ((e.key === "Delete" || e.key === "Backspace") && selectedId) deleteSelected();
      if (e.key === "PageDown" || e.key === "ArrowRight") goToPage(1);
      if (e.key === "PageUp" || e.key === "ArrowLeft") goToPage(-1);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [selectedId, deleteSelected, goToPage]);

  async function onOpen() {
    if ((dirty || regions.length > 0) && !(await ask("Bỏ các thay đổi chưa lưu của Tài liệu này?", { kind: "warning" }))) {
      return;
    }
    const picked = await open({ multiple: false, filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (!picked) return;
    try {
      const opened = await openDocument(picked, autoSuggest);
      images.current.clear();
      generation.current = opened.generation;
      const early = ocrByGeneration.current.get(opened.generation);
      setPath(picked);
      setPages(opened.pages);
      setPage(0);
      setRegions([]);
      setSelectedId(null);
      setSelectedMention(null);
      setCase(EMPTY_CASE, false);
      setDirty(false);
      setResults([]);
      if (early) applyOcr(opened.generation, early);
      else setOcr({ state: "running", done: 0, total: opened.pages.length });
      setStatus(`${opened.pages.length} trang`);
    } catch (e) {
      setStatus(`Không mở được Tài liệu: ${e}`);
    }
  }

  async function onExport() {
    if (!path) return;
    const output = await save({
      defaultPath: await defaultOutputPath(path),
      filters: [{ name: "PDF", extensions: ["pdf"] }],
    });
    if (!output) return;
    setStatus("");
    setExporting({ done: 0, total: pages.length });
    try {
      await exportRedacted(regions, output);
      setDirty(false);
      setStatus(`Đã xuất Bản đã che: ${output}`);
    } catch (e) {
      setStatus(`Xuất thất bại: ${e}`);
    } finally {
      setExporting(null);
    }
  }

  async function attachSelected(target: Target, details?: NewEntityDetails) {
    const region = regions.find((r) => r.id === selectedId);
    if (!region) return;
    setCase(await addRegion(target, region, details));
    setRegions((rs) => rs.filter((r) => r.id !== region.id));
    setSelectedId(null);
  }

  async function removeSelectedMention() {
    if (!selectedMention) return;
    setCase(await removeMention(selectedMention));
  }

  const info = pages[page];
  const scale = (VIEW_DPI / 72) * zoom * (1 / window.devicePixelRatio);
  const onPage = regions.filter((r) => r.page === page);
  const ocrRunning = ocr.state === "running";

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100vh", fontFamily: "system-ui, sans-serif" }}>
      <header style={{ display: "flex", gap: 8, alignItems: "center", padding: 8, borderBottom: "1px solid #ddd" }}>
        <button onClick={onOpen}>Mở Tài liệu…</button>
        <label title="Tắt khi đánh dấu Dữ liệu chuẩn" style={{ fontSize: 13 }}>
          <input
            type="checkbox"
            checked={autoSuggest}
            onChange={(e) => {
              setAutoSuggest(e.target.checked);
              localStorage.setItem(SUGGEST_KEY, e.target.checked ? "on" : "off");
            }}
          />{" "}
          Tự đề xuất khi mở
        </label>
        <button
          onClick={onExport}
          disabled={!path || ocrRunning || exporting !== null}
          title={ocrRunning ? "Chờ OCR xong" : undefined}
        >
          {exporting ? `Đang xuất ${exporting.done}/${exporting.total}…` : "Xuất Bản đã che…"}
        </button>
        {path && (
          <>
            <span style={{ marginLeft: 16 }}>
              <button onClick={() => goToPage(-1)} disabled={page === 0}>
                ‹
              </button>{" "}
              Trang {page + 1}/{pages.length}{" "}
              <button onClick={() => goToPage(1)} disabled={page >= pages.length - 1}>
                ›
              </button>
            </span>
            <span>
              <button onClick={() => setZoom((z) => Math.max(0.25, z - 0.25))}>−</button> {Math.round(zoom * 100)}%{" "}
              <button onClick={() => setZoom((z) => Math.min(4, z + 0.25))}>+</button>
            </span>
            <button onClick={deleteSelected} disabled={!selectedId}>
              Xoá Vùng che
            </button>
            <span style={{ color: "#555" }}>
              {regions.length} Vùng che vẽ tay ({onPage.length} trên trang này)
            </span>
          </>
        )}
      </header>
      <div style={{ flex: 1, display: "flex", minHeight: 0 }}>
        <main style={{ flex: 1, overflow: "auto", background: "#eee", padding: 16 }}>
          {info ? (
            <div style={{ width: "fit-content", margin: "0 auto" }}>
              <PageCanvas
                page={page}
                info={info}
                imageUrl={imageUrl}
                scale={scale}
                regions={onPage}
                entityRegions={caseState.regions.filter((r) => r.region.page === page)}
                hitRegions={results.flatMap((r) => r.mention.regions.filter((g) => g.page === page))}
                keptRegions={caseState.kept_regions.filter((r) => r.page === page)}
                selectedId={selectedId}
                onSelect={setSelectedId}
                selectedMention={selectedMention}
                onSelectMention={setSelectedMention}
                onAdd={(r) => setRegions((rs) => [...rs, r])}
                onChange={(r) => setRegions((rs) => rs.map((x) => (x.id === r.id ? r : x)))}
              />
            </div>
          ) : (
            <p style={{ textAlign: "center", color: "#666" }}>
              Mở một Tài liệu PDF scan. Tìm tên để che hàng loạt, hoặc kéo chuột trên trang để vẽ Vùng che, rồi xuất
              Bản đã che.
            </p>
          )}
        </main>
        {path && (
          <aside
            style={{
              width: 360,
              borderLeft: "1px solid #ddd",
              padding: 10,
              overflow: "auto",
              display: "flex",
              flexDirection: "column",
              gap: 16,
            }}
          >
            <SelectionPanel
              entityTypes={types}
              entities={caseState.entities}
              regionSelected={selectedId !== null}
              selectedMention={selectedMention}
              caseReady={ocr.state === "done"}
              onAttach={attachSelected}
              onRemoveMention={removeSelectedMention}
            />
            <SearchPanel
              key={generation.current}
              caseReady={ocr.state === "done"}
              entityTypes={types}
              entities={caseState.entities}
              onSearch={search}
              onApply={async (target, mentions, details) => setCase(await addMentions(target, mentions, details))}
              onResults={setResults}
              onGoTo={setPage}
            />
            <EntityList
              entityTypes={types}
              entities={caseState.entities}
              onGoTo={setPage}
              onRemove={async (id) => setCase(await removeEntity(id))}
              onKeep={async (id, kept) => setCase(await setKept(id, kept))}
              onRelabel={async (id, label) => setCase(await setCustomLabel(id, label))}
            />
            <GroundTruthPanel
              documentPath={path}
              caseReady={ocr.state === "done"}
              unattached={regions.length}
              onSaved={() => setDirty(false)}
              onOpened={(v) => setCase(v, false)}
            />
          </aside>
        )}
      </div>
      <footer style={{ padding: "4px 8px", borderTop: "1px solid #ddd", fontSize: 13, display: "flex", gap: 16 }}>
        <span>{status}</span>
        {ocr.state === "running" && (
          <span>
            Đang OCR {ocr.done}/{ocr.total} trang…
          </span>
        )}
        {ocr.state === "failed" && (
          <span style={{ color: "#b91c1c" }}>
            OCR thất bại: {ocr.error}. Vẫn che tay và xuất được, nhưng Bản đã che sẽ không có lớp chữ.
          </span>
        )}
      </footer>
    </div>
  );
}
