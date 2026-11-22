// Màn Duyệt của một Tài liệu (một tab): trang đang xem, Vùng che, tìm để che,
// danh sách Thực thể, dữ liệu chuẩn. Mỗi tab có Hồ sơ riêng; tab bị ẩn giữ
// nguyên trạng thái nhưng bỏ ảnh trang khỏi bộ nhớ.
import { useCallback, useEffect, useRef, useState } from "react";
import { PageCanvas } from "./PageCanvas";
import { SearchPanel } from "./SearchPanel";
import { EntityList } from "./EntityList";
import { SelectionPanel } from "./SelectionPanel";
import { GroundTruthPanel } from "./GroundTruthPanel";
import { PageImages } from "./pageImages";
import { TextLayer, type TextSelection } from "./TextLayer";
import { SelectionMenu } from "./SelectionMenu";
import { OcrBanner, type Ocr } from "./OcrBanner";
import {
  addManualRegion,
  addMentions,
  attachManualRegion,
  caseView,
  removeEntity,
  removeMention,
  mergeEntities,
  splitEntity,
  markReviewed,
  findEntities,
  pageWords,
  redo,
  removeManualRegion,
  undo,
  updateManualRegion,
  editEntity,
  setKept,
  search,
  suggest,
  type CaseView,
  type DocId,
  type EntityTypeInfo,
  type EntityId,
  type EntityType,
  type Mention,
  type MentionRef,
  type WordView,
  type NewEntityDetails,
  type Target,
  type PageInfo,
  type QueryKind,
  type SearchResult,
} from "./engine";

/** Độ phân giải ảnh hiển thị; Bản đã che luôn xuất ở độ phân giải gốc. */
const VIEW_DPI = 144;

const EMPTY_CASE: CaseView = { entities: [], regions: [], kept_regions: [], manual_regions: [], can_undo: false, can_redo: false };

interface Props {
  doc: DocId;
  path: string;
  pages: PageInfo[];
  /** Tab đang xem: chỉ tab này nhận phím tắt và giữ ảnh trang. */
  active: boolean;
  ocr: Ocr;
  /** Lúc Tài liệu bắt đầu OCR, để ước thời gian còn lại. */
  ocrStartedAt: number;
  /** Mở với "Tự đề xuất khi mở": Đề xuất chạy ngay sau OCR. */
  suggestOnOpen: boolean;
  types: EntityTypeInfo[];
  /** Các Loại được tự nhận diện (Cài đặt). */
  suggestTypes: EntityType[];
  /** Hồ sơ vừa đổi: có thay đổi chưa xuất. Không đổi giữa các lần vẽ (để không tải lại Hồ sơ), như `onSaved`. */
  onChanged(doc: DocId): void;
  /** Vừa lưu dữ liệu chuẩn. */
  onSaved(doc: DocId): void;
  /** Đang xuất (tab nào cũng được): chỉ xuất một Tài liệu một lúc. */
  exporting: boolean;
  /** Tiến độ xuất Tài liệu này. */
  exportProgress: { done: number; total: number } | null;
  /** Hỏi chỗ lưu rồi xuất Bản đã che; trả về thông báo (`null` khi huỷ). */
  onExport(): Promise<string | null>;
}

export function DocumentView(p: Props) {
  const { doc, pages } = p;
  const [page, setPage] = useState(0);
  const [zoom, setZoom] = useState(1);
  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const images = useRef(new PageImages(doc, VIEW_DPI));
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
  const [status, setStatus] = useState(`${pages.length} trang`);
  const [caseState, setCaseState] = useState<CaseView>(EMPTY_CASE);
  const [results, setResults] = useState<SearchResult[]>([]);
  /** Đề xuất đã chạy (hoặc sẽ chạy ngay sau OCR) cho Tài liệu này. */
  const [suggested, setSuggested] = useState(p.suggestOnOpen);
  const [suggesting, setSuggesting] = useState(false);
  const { onChanged } = p;
  /** Vùng che vẽ tay chưa gắn Thực thể. */
  const regions = caseState.manual_regions;

  /**
   * Hồ sơ vừa đổi: chỉ số Lần nhắc đang chọn có thể đã trỏ sang Lần nhắc khác,
   * nên bỏ chọn; Vùng che vẽ tay và Thực thể đang chọn có thể đã mất (Hoàn tác).
   */
  const setCase = useCallback(
    (v: CaseView, changed = true) => {
      setCaseState(v);
      setSelectedMention(null);
      setSelectedId((id) => (v.manual_regions.some((r) => r.id === id) ? id : null));
      const exists = (id: EntityId) => v.entities.some((e) => e.id === id);
      setFocused((id) => (id !== null && exists(id) ? id : null));
      setRecent((r) => (r.every(exists) ? r : r.filter(exists)));
      if (changed) onChanged(doc);
    },
    [onChanged, doc],
  );

  /** Một thao tác Duyệt xong: hiện màn Duyệt mới, hoặc báo lỗi. */
  const apply = useCallback(
    async (change: Promise<CaseView>) => {
      try {
        setCase(await change);
      } catch (e) {
        setStatus(`Lỗi: ${e}`);
      }
    },
    [setCase],
  );

  // OCR xong: lấy Hồ sơ (đã có Đề xuất nếu mở với Tự đề xuất).
  useEffect(() => {
    if (p.ocr.state !== "done") return;
    let cancelled = false;
    void caseView(doc).then((v) => !cancelled && setCase(v, false));
    return () => {
      cancelled = true;
    };
  }, [p.ocr.state, doc, setCase]);

  useEffect(() => {
    const cache = images.current;
    // Tab ẩn: bỏ ảnh trang khỏi bộ nhớ, dựng lại khi quay về.
    if (!p.active) {
      cache.clear();
      return setImageUrl(null);
    }
    const neighbours = [page + 1, page - 1].filter((n) => n >= 0 && n < pages.length);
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
  }, [p.active, pages, page]);

  // Lật trang thì đóng menu bôi đen (đoạn chữ đã chọn thuộc trang cũ).
  useEffect(() => setMenu(null), [page]);

  useEffect(() => {
    if (p.ocr.state !== "done") return setWords([]);
    let cancelled = false;
    pageWords(doc, page)
      .then((w) => !cancelled && setWords(w))
      .catch(() => !cancelled && setWords([]));
    return () => {
      cancelled = true;
    };
  }, [p.ocr.state, doc, page]);

  useEffect(() => {
    if (!p.active) return setShiftHeld(false);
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
  }, [p.active]);

  /** Gợi ý Thực thể trong menu bôi đen (không đổi giữa các lần vẽ). */
  const findInCase = useCallback((query: string, kind: QueryKind) => findEntities(doc, query, kind), [doc]);

  const goToPage = useCallback(
    (delta: number) => setPage((n) => Math.min(Math.max(n + delta, 0), pages.length - 1)),
    [pages.length],
  );

  const deleteSelected = useCallback(() => {
    if (selectedId) void apply(removeManualRegion(doc, selectedId));
  }, [selectedId, apply, doc]);

  /** Lịch sử trống thì không làm gì (không đánh dấu tab là có thay đổi). */
  const onUndo = useCallback(() => {
    if (caseState.can_undo) void apply(undo(doc));
  }, [caseState.can_undo, apply, doc]);
  const onRedo = useCallback(() => {
    if (caseState.can_redo) void apply(redo(doc));
  }, [caseState.can_redo, apply, doc]);

  useEffect(() => {
    if (!p.active) return;
    const onKey = (e: KeyboardEvent) => {
      // Trong ô gõ chữ, Cmd/Ctrl+Z là Hoàn tác chữ vừa gõ của ô đó.
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "z" && !typingIn(e.target)) {
        e.preventDefault();
        if (e.shiftKey) onRedo();
        else onUndo();
        return;
      }
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
      if ((e.key === "Delete" || e.key === "Backspace") && selectedId) deleteSelected();
      if (e.key === "PageDown" || e.key === "ArrowRight") goToPage(1);
      if (e.key === "PageUp" || e.key === "ArrowLeft") goToPage(-1);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [p.active, selectedId, deleteSelected, goToPage, onUndo, onRedo]);

  async function onExport() {
    setStatus("");
    const message = await p.onExport();
    if (message) setStatus(message);
  }

  /** Đề xuất các Loại đã chọn trong Cài đặt; Thực thể đã có giữ nguyên. */
  async function onSuggest() {
    const before = caseState.entities.length;
    setSuggesting(true);
    try {
      const view = await suggest(doc, p.suggestTypes);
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
    const view = await addMentions(doc, target, mentions, details, declined);
    setCase(view);
    const used = "Existing" in target ? target.Existing : view.entities.find((e) => !before.has(e.id))?.id;
    if (used !== undefined) setRecent((r) => [used, ...r.filter((x) => x !== used)].slice(0, 20));
  }

  /** Đoạn chữ bôi đen trên trang `onPage` thành Lần nhắc (engine dựng lại chữ và Vùng che). */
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
    if (!selectedId) return;
    setCase(await attachManualRegion(doc, selectedId, target, details));
  }

  async function removeSelectedMention() {
    if (!selectedMention) return;
    setCase(await removeMention(doc, selectedMention));
  }

  const info = pages[page];
  const scale = (VIEW_DPI / 72) * zoom * (1 / window.devicePixelRatio);
  const onPage = regions.filter((r) => r.page === page);
  const ocrDone = p.ocr.state === "done";
  const ocrPending = p.ocr.state === "running" || p.ocr.state === "queued";
  const chosenTypeNames = p.types
    .filter((t) => p.suggestTypes.includes(t.id))
    .map((t) => t.name)
    .join(", ");

  return (
    <div style={{ display: p.active ? "flex" : "none", flexDirection: "column", flex: 1, minHeight: 0 }}>
      <div style={{ display: "flex", gap: 8, alignItems: "center", padding: "6px 8px", borderBottom: "1px solid #ddd" }}>
        {p.ocr.state !== "failed" && (
          <button
            onClick={() => void onSuggest()}
            disabled={!ocrDone || suggesting || p.suggestTypes.length === 0}
            title={
              !ocrDone
                ? "Chờ OCR xong"
                : p.suggestTypes.length === 0
                  ? "Chưa chọn Loại nào trong Cài đặt"
                  : `Nhận diện tự động (${chosenTypeNames}) trên Tài liệu này: thêm Đề xuất thành Thực thể, giữ nguyên các Thực thể đã có và chỗ đã bỏ. Không dùng khi đánh dấu Dữ liệu chuẩn.`
            }
          >
            {suggesting ? "Đang đề xuất…" : "Đề xuất"}
          </button>
        )}
        <button
          onClick={() => void onExport()}
          disabled={ocrPending || p.exporting}
          title={ocrPending ? "Chờ OCR xong" : undefined}
        >
          {p.exportProgress ? `Đang xuất ${p.exportProgress.done}/${p.exportProgress.total}…` : "Xuất Bản đã che…"}
        </button>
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
        <span>
          <button onClick={onUndo} disabled={!caseState.can_undo} title="Hoàn tác (Cmd/Ctrl+Z)">
            ↶ Hoàn tác
          </button>{" "}
          <button onClick={onRedo} disabled={!caseState.can_redo} title="Làm lại (Shift+Cmd/Ctrl+Z)">
            ↷ Làm lại
          </button>
        </span>
        <button onClick={deleteSelected} disabled={!selectedId}>
          Xoá Vùng che
        </button>
        <span style={{ color: "#555" }}>
          {regions.length} Vùng che vẽ tay ({onPage.length} trên trang này) · Bôi đen chữ để che · Giữ Shift để vẽ
        </span>
      </div>
      <OcrBanner
        ocr={p.ocr}
        pages={pages.length}
        startedAt={p.ocrStartedAt}
        withSuggestions={suggested}
        entities={caseState.entities.length}
      />
      <div style={{ flex: 1, display: "flex", minHeight: 0 }}>
        <main style={{ flex: 1, overflow: "auto", background: "#eee", padding: 16 }}>
          {info && (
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
                onAdd={(r) => void apply(addManualRegion(doc, r))}
                onChange={(r) => void apply(updateManualRegion(doc, r))}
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
          )}
        </main>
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
            entityTypes={p.types}
            entities={caseState.entities}
            regionSelected={selectedId !== null}
            selectedMention={selectedMention}
            caseReady={ocrDone}
            onAttach={attachSelected}
            onRemoveMention={removeSelectedMention}
          />
          <SearchPanel
            caseReady={ocrDone}
            entityTypes={p.types}
            entities={caseState.entities}
            onSearch={(query, options) => search(doc, query, options)}
            onApply={addAndRemember}
            request={searchRequest}
            onResults={setResults}
            onGoTo={setPage}
          />
          <EntityList
            entityTypes={p.types}
            entities={caseState.entities}
            focused={focused}
            onFocus={setFocused}
            onGoTo={setPage}
            onGoToMention={(at, n) => {
              setPage(n);
              setSelectedMention(at);
            }}
            onRemove={async (id) => setCase(await removeEntity(doc, id))}
            onKeep={async (id, kept) => setCase(await setKept(doc, id, kept))}
            onEdit={async (id, edit) => setCase(await editEntity(doc, id, edit))}
            onMerge={async (from, into) => {
              setCase(await mergeEntities(doc, from, into));
              setFocused(into);
            }}
            onSplit={async (id, indices) => setCase(await splitEntity(doc, id, indices))}
            onReviewed={async (at) => setCase(await markReviewed(doc, at))}
          />
          <GroundTruthPanel
            doc={doc}
            documentPath={p.path}
            caseReady={ocrDone}
            unattached={regions.length}
            onSaved={() => p.onSaved(doc)}
            onOpened={(v) => {
              setCase(v, false);
              setRecent([]);
            }}
          />
        </aside>
      </div>
      {menu && (
        <SelectionMenu
          at={menu.at}
          text={menu.selection.text}
          entityTypes={p.types}
          entities={caseState.entities}
          recent={recent}
          onFind={findInCase}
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
        {p.exportProgress && (
          <span style={{ display: "flex", gap: 6, alignItems: "center" }}>
            Đang xuất trang {p.exportProgress.done}/{p.exportProgress.total}…
            <progress value={p.exportProgress.done} max={Math.max(p.exportProgress.total, 1)} />
          </span>
        )}
      </footer>
    </div>
  );
}

/** Ô gõ chữ (không phải ô tick, nút hay ô chọn): phím tắt sửa chữ thuộc về nó. */
function typingIn(target: EventTarget | null): boolean {
  if (target instanceof HTMLTextAreaElement) return true;
  if (target instanceof HTMLInputElement) return !NOT_TYPING.has(target.type);
  return target instanceof HTMLElement && target.isContentEditable;
}

const NOT_TYPING = new Set(["checkbox", "radio", "button", "submit", "reset", "range", "color", "file"]);
