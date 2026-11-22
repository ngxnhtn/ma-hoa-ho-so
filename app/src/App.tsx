import { useCallback, useEffect, useRef, useState } from "react";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { PageCanvas, type EditableRegion } from "./PageCanvas";
import { SearchPanel } from "./SearchPanel";
import { EntityList } from "./EntityList";
import { SelectionPanel } from "./SelectionPanel";
import { GroundTruthPanel } from "./GroundTruthPanel";
import { PageImages } from "./pageImages";
import { TextLayer, type TextSelection } from "./TextLayer";
import { SelectionMenu } from "./SelectionMenu";
import { OcrBanner, type Ocr } from "./OcrBanner";
import { SettingsDialog, loadSuggestTypes, saveSuggestTypes } from "./SettingsDialog";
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
  mergeEntities,
  splitEntity,
  markReviewed,
  onExportProgress,
  pageWords,
  editEntity,
  setKept,
  search,
  suggest,
  type CaseView,
  type EntityTypeInfo,
  type EntityId,
  type EntityType,
  type Mention,
  type MentionRef,
  type WordView,
  type NewEntityDetails,
  type Target,
  type PageInfo,
  type SearchResult,
} from "./engine";

/** Độ phân giải ảnh hiển thị; Bản đã che luôn xuất ở độ phân giải gốc. */
const VIEW_DPI = 144;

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
  /** Thực thể đang mở trong danh sách: tô sáng mọi Vùng che của nó. */
  const [focused, setFocused] = useState<EntityId | null>(null);
  /** Từ OCR của trang đang xem (lớp chữ bôi đen được). */
  const [words, setWords] = useState<WordView[]>([]);
  /** Đang giữ Shift: chuột dùng để vẽ, sửa Vùng che thay vì bôi đen chữ. */
  const [shiftHeld, setShiftHeld] = useState(false);
  /** Menu sau khi bôi đen chữ. */
  const [menu, setMenu] = useState<{ at: { x: number; y: number }; page: number; selection: TextSelection } | null>(
    null,
  );
  /** Thực thể vừa dùng, gần nhất trước (cho menu "Thêm vào"). */
  const [recent, setRecent] = useState<EntityId[]>([]);
  const [searchRequest, setSearchRequest] = useState<{ text: string; nonce: number } | null>(null);
  const [status, setStatus] = useState("");
  const [ocr, setOcr] = useState<Ocr>({ state: "idle" });
  /** Lúc bắt đầu OCR Tài liệu đang mở, để ước thời gian còn lại. */
  const [ocrStartedAt, setOcrStartedAt] = useState(0);
  const [caseState, setCaseState] = useState<CaseView>(EMPTY_CASE);
  /** Có thay đổi chưa lưu (chưa xuất Bản đã che hay lưu dữ liệu chuẩn). */
  const [dirty, setDirty] = useState(false);
  /** Đếm số lần sửa, để biết có sửa gì trong lúc đang xuất không. */
  const revision = useRef(0);
  const [results, setResults] = useState<SearchResult[]>([]);
  const [types, setTypes] = useState<EntityTypeInfo[]>([]);
  /** Tự biến Đề xuất thành Thực thể khi mở Tài liệu (tắt khi đánh dấu Dữ liệu chuẩn). */
  const [autoSuggest, setAutoSuggest] = useState(() => localStorage.getItem(SUGGEST_KEY) !== "off");
  /** Các Loại thực thể được tự nhận diện (Cài đặt). */
  const [suggestTypes, setSuggestTypes] = useState<EntityType[]>(loadSuggestTypes);
  const [settingsOpen, setSettingsOpen] = useState(false);
  /** Đề xuất đã chạy (hoặc sẽ chạy ngay sau OCR) cho Tài liệu đang mở. */
  const [suggested, setSuggested] = useState(false);
  const [suggesting, setSuggesting] = useState(false);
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
    if (changed) {
      setDirty(true);
      revision.current += 1;
    }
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

  // Vùng che vẽ tay đổi cũng là sửa.
  useEffect(() => {
    revision.current += 1;
  }, [regions]);

  // Lật trang thì đóng menu bôi đen (đoạn chữ đã chọn thuộc trang cũ).
  useEffect(() => setMenu(null), [page, path]);

  useEffect(() => {
    const unlisten = onExportProgress((p) => setExporting(p));
    return () => void unlisten.then((u) => u());
  }, []);

  useEffect(() => {
    if (ocr.state !== "done") return setWords([]);
    let cancelled = false;
    pageWords(page)
      .then((w) => !cancelled && setWords(w))
      .catch(() => !cancelled && setWords([]));
    return () => {
      cancelled = true;
    };
  }, [ocr.state, page, path]);

  useEffect(() => {
    const down = (e: KeyboardEvent) => e.key === "Shift" && setShiftHeld(true);
    const up = (e: KeyboardEvent) => e.key === "Shift" && setShiftHeld(false);
    const blur = () => setShiftHeld(false);
    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", blur);
    return () => {
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
      window.removeEventListener("blur", blur);
    };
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
      const startedAt = Date.now();
      const opened = await openDocument(picked, autoSuggest ? suggestTypes : null);
      setOcrStartedAt(startedAt);
      setSuggested(autoSuggest);
      images.current.clear();
      generation.current = opened.generation;
      const early = ocrByGeneration.current.get(opened.generation);
      setPath(picked);
      setPages(opened.pages);
      setPage(0);
      setRegions([]);
      setSelectedId(null);
      setSelectedMention(null);
      setFocused(null);
      setCase(EMPTY_CASE, false);
      setDirty(false);
      setRecent([]);
      setSearchRequest(null);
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
    const startedAt = revision.current;
    try {
      await exportRedacted(regions, output);
      // Sửa trong lúc đang xuất thì chưa có trong file vừa xuất: vẫn là chưa lưu.
      if (revision.current === startedAt) setDirty(false);
      setStatus(`Đã xuất Bản đã che: ${output}`);
    } catch (e) {
      setStatus(`Xuất thất bại: ${e}`);
    } finally {
      setExporting(null);
    }
  }

  /** Đề xuất cho Tài liệu đã mở mà không Tự đề xuất; Thực thể đã có giữ nguyên. */
  async function onSuggest() {
    const g = generation.current;
    const before = caseState.entities.length;
    setSuggesting(true);
    try {
      const view = await suggest(suggestTypes);
      if (g !== generation.current) return;
      setCase(view);
      setSuggested(true);
      setStatus(`Đề xuất đã thêm ${view.entities.length - before} Thực thể, hãy soát lại`);
    } catch (e) {
      setStatus(`Đề xuất thất bại: ${e}`);
    } finally {
      setSuggesting(false);
    }
  }

  /** Gắn Lần nhắc vào Thực thể và nhớ Thực thể đó là "vừa dùng". */
  async function addAndRemember(target: Target, mentions: Mention[], details?: NewEntityDetails, declined?: Mention[]) {
    const before = new Set(caseState.entities.map((e) => e.id));
    const view = await addMentions(target, mentions, details, declined);
    setCase(view);
    const used = "Existing" in target ? target.Existing : view.entities.find((e) => !before.has(e.id))?.id;
    if (used !== undefined) setRecent((r) => [used, ...r.filter((x) => x !== used)].slice(0, 20));
  }

  /** Đoạn chữ bôi đen thành Lần nhắc (engine dựng lại chữ và Vùng che từ đoạn ký tự). */
  /** Đoạn chữ bôi đen trên trang `onPage` thành Lần nhắc. */
  function selectionMention(sel: TextSelection, onPage: number): Mention {
    return {
      text: sel.text,
      spans: sel.spans.map((s) => ({ page: onPage, word: s.word, chars: { start: s.start, end: s.end } })),
      regions: [],
    };
  }

  /** Bấm (không kéo) trên lớp chữ: chọn Vùng che vẽ tay hoặc Lần nhắc tại đó. */
  function clickAt(pt: { x: number; y: number }) {
    const inside = (r: { x: number; y: number; width: number; height: number }) =>
      pt.x >= r.x && pt.x <= r.x + r.width && pt.y >= r.y && pt.y <= r.y + r.height;
    const manual = onPage.find(inside);
    const mention = caseState.regions.find((r) => r.region.page === page && r.mention && inside(r.region));
    setSelectedId(manual?.id ?? null);
    setSelectedMention(manual ? null : (mention?.mention ?? null));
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
  const chosenTypeNames = types
    .filter((t) => suggestTypes.includes(t.id))
    .map((t) => t.name)
    .join(", ");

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
        {path && ocr.state !== "failed" && (
          <button
            onClick={() => void onSuggest()}
            disabled={ocr.state !== "done" || suggesting || suggestTypes.length === 0}
            title={
              ocr.state !== "done"
                ? "Chờ OCR xong"
                : suggestTypes.length === 0
                  ? "Chưa chọn Loại nào trong Cài đặt"
                  : `Nhận diện tự động (${chosenTypeNames}) trên Tài liệu này: thêm Đề xuất thành Thực thể, giữ nguyên các Thực thể đã có và chỗ đã bỏ. Không dùng khi đánh dấu Dữ liệu chuẩn.`
            }
          >
            {suggesting ? "Đang đề xuất…" : "Đề xuất"}
          </button>
        )}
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
              {regions.length} Vùng che vẽ tay ({onPage.length} trên trang này) · Bôi đen chữ để che · Giữ Shift để vẽ
            </span>
          </>
        )}
        <button onClick={() => setSettingsOpen(true)} style={{ marginLeft: "auto" }} title="Chọn các Loại thực thể được tự nhận diện">
          ⚙ Cài đặt
        </button>
      </header>
      {settingsOpen && (
        <SettingsDialog
          entityTypes={types}
          suggestTypes={suggestTypes}
          onChange={(t) => {
            setSuggestTypes(t);
            saveSuggestTypes(t);
          }}
          onClose={() => setSettingsOpen(false)}
        />
      )}
      {path && (
        <OcrBanner
          ocr={ocr}
          pages={pages.length}
          startedAt={ocrStartedAt}
          withSuggestions={suggested}
          entities={caseState.entities.length}
        />
      )}
      <div style={{ flex: 1, display: "flex", minHeight: 0 }}>
        <main style={{ flex: 1, overflow: "auto", background: "#eee", padding: 16 }}>
          {info ? (
            <div style={{ width: "fit-content", margin: "0 auto", position: "relative" }}>
              <PageCanvas
                page={page}
                info={info}
                imageUrl={imageUrl}
                scale={scale}
                regions={onPage}
                entityRegions={caseState.regions.filter((r) => r.region.page === page)}
                hitRegions={results.flatMap((r) => r.mention.regions.filter((g) => g.page === page))}
                keptRegions={caseState.kept_regions.filter((r) => r.region.page === page)}
                selectedId={selectedId}
                onSelect={setSelectedId}
                selectedMention={selectedMention}
                onSelectMention={setSelectedMention}
                focusedEntity={focused}
                onAdd={(r) => setRegions((rs) => [...rs, r])}
                onChange={(r) => setRegions((rs) => rs.map((x) => (x.id === r.id ? r : x)))}
              />
              {words.length > 0 && imageUrl && (
                <TextLayer
                  words={words}
                  scale={scale}
                  width={info.width_pt * scale}
                  height={info.height_pt * scale}
                  passThrough={shiftHeld}
                  onSelect={(selection, at) => setMenu({ selection, at, page })}
                  onClick={clickAt}
                />
              )}
            </div>
          ) : (
            <p style={{ textAlign: "center", color: "#666" }}>
              Mở một Tài liệu PDF scan. Khi OCR xong: bôi đen chữ trên trang để che, hoặc tìm để che hàng loạt; giữ
              Shift và kéo để vẽ Vùng che. Rồi xuất Bản đã che.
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
              onApply={addAndRemember}
              request={searchRequest}
              onResults={setResults}
              onGoTo={setPage}
            />
            <EntityList
              entityTypes={types}
              entities={caseState.entities}
              focused={focused}
              onFocus={setFocused}
              onGoTo={setPage}
              onGoToMention={(at, p) => {
                setPage(p);
                setSelectedMention(at);
              }}
              onRemove={async (id) => setCase(await removeEntity(id))}
              onKeep={async (id, kept) => setCase(await setKept(id, kept))}
              onEdit={async (id, edit) => setCase(await editEntity(id, edit))}
              onMerge={async (from, into) => {
                setCase(await mergeEntities(from, into));
                setFocused(into);
              }}
              onSplit={async (id, indices) => setCase(await splitEntity(id, indices))}
              onReviewed={async (at) => setCase(await markReviewed(at))}
            />
            <GroundTruthPanel
              documentPath={path}
              caseReady={ocr.state === "done"}
              unattached={regions.length}
              onSaved={() => setDirty(false)}
              onOpened={(v) => {
                setCase(v, false);
                setRecent([]);
              }}
            />
          </aside>
        )}
      </div>
      {menu && (
        <SelectionMenu
          at={menu.at}
          text={menu.selection.text}
          entityTypes={types}
          entities={caseState.entities}
          recent={recent}
          onAdd={(target, details) => addAndRemember(target, [selectionMention(menu.selection, menu.page)], details)}
          onSearch={(text) => setSearchRequest({ text, nonce: Date.now() })}
          onClose={() => {
            setMenu(null);
            window.getSelection()?.removeAllRanges();
          }}
        />
      )}
      <footer style={{ padding: "4px 8px", borderTop: "1px solid #ddd", fontSize: 13, display: "flex", gap: 16 }}>
        <span>{status}</span>
        {exporting && (
          <span style={{ display: "flex", gap: 6, alignItems: "center" }}>
            Đang xuất trang {exporting.done}/{exporting.total}…
            <progress value={exporting.done} max={Math.max(exporting.total, 1)} />
          </span>
        )}
      </footer>
    </div>
  );
}
