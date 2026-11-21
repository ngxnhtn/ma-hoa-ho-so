import { useCallback, useEffect, useRef, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { PageCanvas, type EditableRegion } from "./PageCanvas";
import { SearchPanel } from "./SearchPanel";
import { EntityList } from "./EntityList";
import {
  addMentions,
  caseView,
  defaultOutputPath,
  entityTypes as fetchEntityTypes,
  exportRedacted,
  onOcrEvents,
  openDocument,
  removeEntity,
  renderPage,
  search,
  type CaseView,
  type EntityType,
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

const EMPTY_CASE: CaseView = { entities: [], boxes: [] };

export function App() {
  const [path, setPath] = useState<string | null>(null);
  const [pages, setPages] = useState<PageInfo[]>([]);
  const [page, setPage] = useState(0);
  const [zoom, setZoom] = useState(1);
  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const [regions, setRegions] = useState<EditableRegion[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [status, setStatus] = useState("");
  const [ocr, setOcr] = useState<Ocr>({ state: "idle" });
  const [kase, setCase] = useState<CaseView>(EMPTY_CASE);
  const [results, setResults] = useState<SearchResult[]>([]);
  const [types, setTypes] = useState<{ id: EntityType; name: string }[]>([]);
  const generation = useRef(0);

  useEffect(() => {
    void fetchEntityTypes().then(setTypes);
    const unlisten = onOcrEvents(
      (p) => {
        if (p.generation === generation.current) setOcr({ state: "running", done: p.done, total: p.total });
      },
      (f) => {
        if (f.generation !== generation.current) return;
        if (f.error) {
          setOcr({ state: "failed", error: f.error });
        } else {
          setOcr({ state: "done" });
          void caseView().then(setCase);
        }
      },
    );
    return () => void unlisten.then((u) => u());
  }, []);

  useEffect(() => {
    setImageUrl(null);
    if (!path || pages.length === 0) return;
    let url: string | null = null;
    let cancelled = false;
    renderPage(page, VIEW_DPI)
      .then((u) => {
        url = u;
        if (!cancelled) setImageUrl(u);
      })
      .catch((e) => setStatus(`Lỗi hiển thị trang: ${e}`));
    return () => {
      cancelled = true;
      if (url) URL.revokeObjectURL(url);
    };
  }, [path, pages, page]);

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
    const picked = await open({ multiple: false, filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (!picked) return;
    try {
      const opened = await openDocument(picked);
      generation.current = opened.generation;
      setPath(picked);
      setPages(opened.pages);
      setPage(0);
      setRegions([]);
      setSelectedId(null);
      setCase(EMPTY_CASE);
      setResults([]);
      setOcr({ state: "running", done: 0, total: opened.pages.length });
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
    setStatus("Đang xuất…");
    try {
      await exportRedacted(regions, output);
      setStatus(`Đã xuất Bản đã che: ${output}`);
    } catch (e) {
      setStatus(`Xuất thất bại: ${e}`);
    }
  }

  const info = pages[page];
  const scale = (VIEW_DPI / 72) * zoom * (1 / window.devicePixelRatio);
  const onPage = regions.filter((r) => r.page === page);
  const ocrRunning = ocr.state === "running";

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100vh", fontFamily: "system-ui, sans-serif" }}>
      <header style={{ display: "flex", gap: 8, alignItems: "center", padding: 8, borderBottom: "1px solid #ddd" }}>
        <button onClick={onOpen}>Mở Tài liệu…</button>
        <button onClick={onExport} disabled={!path || ocrRunning} title={ocrRunning ? "Chờ OCR xong" : undefined}>
          Xuất Bản đã che…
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
                labeledBoxes={kase.boxes.filter((b) => b.region.page === page)}
                highlights={results.flatMap((r) => r.mention.regions.filter((g) => g.page === page))}
                selectedId={selectedId}
                onSelect={setSelectedId}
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
            <SearchPanel
              enabled={ocr.state === "done"}
              entityTypes={types}
              entities={kase.entities}
              onSearch={search}
              onApply={async (target, mentions) => setCase(await addMentions(target, mentions))}
              onResults={setResults}
              onGoTo={setPage}
            />
            <EntityList
              entityTypes={types}
              entities={kase.entities}
              onGoTo={setPage}
              onRemove={async (id) => setCase(await removeEntity(id))}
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
