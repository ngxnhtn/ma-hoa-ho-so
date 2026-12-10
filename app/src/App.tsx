// Khung app: mở nhiều Tài liệu (chọn nhiều file, kéo thả), mỗi Tài liệu một
// tab; theo dõi hàng đợi OCR; xuất từng tab hoặc tất cả; hỏi lại trước khi
// đóng tab hay đóng app khi còn thay đổi chưa xuất.
import { useCallback, useEffect, useRef, useState } from "react";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { FileText, FolderDown, FolderOpen, Info, Plus, Settings, X } from "lucide-react";
import { DocumentView } from "./DocumentView";
import { OcrStateIcon, ocrFinished, type Ocr } from "./OcrBanner";
import {
  SettingsDialog,
  loadOcrEngine,
  loadSuggestSeals,
  loadSuggestTypes,
  saveOcrEngine,
  saveSuggestSeals,
  saveSuggestTypes,
  usableOcrEngine,
} from "./SettingsDialog";
import {
  closeDocument,
  defaultOutputPath,
  entityTypes as fetchEntityTypes,
  exportRedacted,
  exportReferenceTable,
  exportTarget,
  onExportProgress,
  ocrEngines as fetchOcrEngines,
  onOcrEvents,
  openDocument,
  pickPdfs,
  type DocId,
  type EntityType,
  type EntityTypeInfo,
  type ExportProgress,
  type OcrChoice,
  type OcrEngineInfo,
  type OcrQueue,
  type PageInfo,
  type PersonRedaction,
  type TableFormat,
} from "./engine";
import { type ExportChoice, exportChoiceLabel, exportOptions, loadExportChoice, saveExportChoice } from "./exportPresets";
import { loadPersonRedaction, savePersonRedaction } from "./personRedaction";
import { loadExportAllTableFormat, saveExportAllTableFormat } from "./referenceTable";

const SUGGEST_KEY = "tu-de-xuat-khi-mo";
const PDF_FILTER = [{ name: "PDF", extensions: ["pdf"] }];

/** Một tab: một Tài liệu đang mở. */
interface Tab {
  doc: DocId;
  path: string;
  name: string;
  pages: PageInfo[];
  /** Mở với "Tự đề xuất khi mở". */
  suggestOnOpen: boolean;
}

const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path;

/** Bỏ khoá `doc` khỏi một bảng theo Tài liệu. */
function without<T>(m: Record<DocId, T>, doc: DocId): Record<DocId, T> {
  const rest = { ...m };
  delete rest[doc];
  return rest;
}

export function App() {
  const [tabs, setTabsState] = useState<Tab[]>([]);
  /** Bản mới nhất của `tabs`, cho các việc chạy qua nhiều lần `await`. */
  const tabsRef = useRef<Tab[]>([]);
  const [active, setActive] = useState<DocId | null>(null);
  const [ocrByDoc, setOcrByDoc] = useState<Record<DocId, Ocr>>({});
  const [queue, setQueue] = useState<OcrQueue>({ running: null, waiting: [] });
  const [startedAt, setStartedAt] = useState<Record<DocId, number>>({});
  /** Có thay đổi chưa xuất Bản đã che (hay lưu Dữ liệu chuẩn). */
  const [dirty, setDirty] = useState<Record<DocId, boolean>>({});
  const dirtyRef = useRef(dirty);
  dirtyRef.current = dirty;
  /** Đếm số lần sửa từng Tài liệu, để biết có sửa gì trong lúc đang xuất không. */
  const revisions = useRef<Record<DocId, number>>({});
  const [exporting, setExporting] = useState<ExportProgress | null>(null);
  const [exportingAll, setExportingAll] = useState(false);
  /** Thông báo chung (mở lỗi, kết quả "Xuất tất cả"). */
  const [notice, setNotice] = useState("");
  const [dropping, setDropping] = useState(false);
  const [types, setTypes] = useState<EntityTypeInfo[]>([]);
  /** Tự biến Đề xuất thành Thực thể khi mở Tài liệu (tắt khi đánh dấu Dữ liệu chuẩn). */
  const [autoSuggest, setAutoSuggest] = useState(() => localStorage.getItem(SUGGEST_KEY) !== "off");
  /** Các Nhãn che được tự nhận diện (Cài đặt). */
  const [suggestTypes, setSuggestTypes] = useState<EntityType[]>(loadSuggestTypes);
  /** Đề xuất cả con dấu đỏ (Cài đặt). */
  const [suggestSeals, setSuggestSeals] = useState(loadSuggestSeals);
  const [ocrEngineList, setOcrEngineList] = useState<OcrEngineInfo[]>([]);
  const [ocrEngine, setOcrEngine] = useState<OcrChoice>(loadOcrEngine);
  /** Cách che Người cho Tài liệu mở sau (Cài đặt). */
  const [personRedaction, setPersonRedaction] = useState<PersonRedaction>(loadPersonRedaction);
  /** Mẫu xuất cho mọi lần xuất (Cài đặt). */
  const [exportChoice, setExportChoice] = useState<ExportChoice>(loadExportChoice);
  const exportLabel = exportChoiceLabel(exportChoice);
  /** Bảng đối chiếu xuất kèm khi Xuất tất cả (Cài đặt); `null`: không kèm. */
  const [exportAllTableFormat, setExportAllTableFormat] = useState<TableFormat | null>(loadExportAllTableFormat);
  const [settingsOpen, setSettingsOpen] = useState(false);

  const setTabs = (update: (t: Tab[]) => Tab[]) => {
    tabsRef.current = update(tabsRef.current);
    setTabsState(tabsRef.current);
  };

  const markChanged = useCallback((doc: DocId) => {
    revisions.current[doc] = (revisions.current[doc] ?? 0) + 1;
    setDirty((d) => (d[doc] ? d : { ...d, [doc]: true }));
  }, []);
  const markSaved = useCallback((doc: DocId) => setDirty((d) => ({ ...d, [doc]: false })), []);

  useEffect(() => {
    void fetchEntityTypes().then(setTypes);
    void fetchOcrEngines().then(setOcrEngineList);
    const unlisten = onOcrEvents(
      (p) =>
        setOcrByDoc((m) => {
          // Sự kiện tiến độ đến muộn không được đè trạng thái đã xong.
          if (ocrFinished(m[p.doc])) return m;
          return { ...m, [p.doc]: { state: "running", done: p.done, total: p.total } };
        }),
      (f) =>
        setOcrByDoc((m) => ({ ...m, [f.doc]: f.error ? { state: "failed", error: f.error } : { state: "done" } })),
      (q) => {
        setQueue(q);
        const running = q.running;
        if (running !== null) setStartedAt((m) => (m[running] ? m : { ...m, [running]: Date.now() }));
      },
    );
    return () => void unlisten.then((u) => u());
  }, []);

  useEffect(() => {
    const unlisten = onExportProgress(setExporting);
    return () => void unlisten.then((u) => u());
  }, []);

  /** Trạng thái OCR của một tab, ghép từ sự kiện tiến độ và hàng đợi. */
  function ocrOf(t: Tab): Ocr {
    const known = ocrByDoc[t.doc];
    if (known && (ocrFinished(known) || known.state === "running")) return known;
    if (queue.running === t.doc) return { state: "running", done: 0, total: t.pages.length };
    return { state: "queued", position: queue.waiting.indexOf(t.doc) + 1 };
  }
  /** `ocrOf` của lần vẽ mới nhất, cho việc chạy sau hộp thoại (OCR có thể vừa xong). */
  const ocrOfRef = useRef(ocrOf);
  ocrOfRef.current = ocrOf;

  /** Engine OCR sẽ dùng cho Tài liệu mở từ giờ. */
  const effectiveOcrEngine = usableOcrEngine(ocrEngine, ocrEngineList);

  /**
   * Mở các PDF, mỗi Tài liệu một tab, theo thứ tự chọn. Tab mới không giành
   * chỗ tab đang xem; chọn lại Tài liệu đã có tab thì chuyển sang tab đó.
   */
  async function openPaths(paths: string[]) {
    const errors: string[] = [];
    let opened: DocId | null = null;
    let existing: DocId | null = null;
    for (const path of paths) {
      try {
        const o = await openDocument(
          path,
          autoSuggest ? suggestTypes : null,
          autoSuggest && suggestSeals,
          effectiveOcrEngine,
          personRedaction,
        );
        if (o.already_open) {
          existing ??= o.doc;
          continue;
        }
        const tab = { doc: o.doc, path, name: fileName(path), pages: o.pages, suggestOnOpen: autoSuggest };
        setTabs((ts) => [...ts, tab]);
        opened ??= o.doc;
      } catch (e) {
        errors.push(`${fileName(path)}: ${e}`);
      }
    }
    setActive((a) => existing ?? a ?? opened);
    setNotice(errors.length > 0 ? `Không mở được ${errors.join("; ")}` : "");
  }
  const openPathsRef = useRef(openPaths);
  openPathsRef.current = openPaths;

  async function onOpen() {
    const picked = await pickPdfs();
    if (picked && picked.length > 0) await openPaths(picked);
  }

  // Kéo thả Tài liệu PDF vào cửa sổ.
  useEffect(() => {
    const unlisten = getCurrentWebview().onDragDropEvent((e) => {
      if (e.payload.type === "enter" || e.payload.type === "over") return setDropping(true);
      setDropping(false);
      if (e.payload.type === "drop") {
        const pdfs = e.payload.paths.filter((p) => p.toLowerCase().endsWith(".pdf"));
        if (pdfs.length > 0) void openPathsRef.current(pdfs);
        else setNotice("Chỉ mở được Tài liệu PDF.");
      }
    });
    return () => void unlisten.then((u) => u());
  }, []);

  // Đóng app khi còn thay đổi chưa xuất: hỏi lại.
  useEffect(() => {
    const unlisten = getCurrentWindow().onCloseRequested(async (e) => {
      const unsaved = tabsRef.current.filter((t) => dirtyRef.current[t.doc]).map((t) => t.name);
      if (unsaved.length === 0) return;
      const quit = await ask(`Còn thay đổi chưa xuất ở: ${unsaved.join(", ")}. Thoát và bỏ các thay đổi?`, {
        title: "Thoát",
        kind: "warning",
      });
      if (!quit) e.preventDefault();
    });
    return () => void unlisten.then((u) => u());
  }, []);

  async function closeTab(t: Tab) {
    if (dirty[t.doc]) {
      const go = await ask(`"${t.name}" còn thay đổi chưa xuất (hay chưa lưu Dữ liệu chuẩn). Đóng tab và bỏ các thay đổi?`, {
        title: "Đóng tab",
        kind: "warning",
      });
      if (!go) return;
    }
    await closeDocument(t.doc);
    const i = tabsRef.current.findIndex((x) => x.doc === t.doc);
    setTabs((ts) => ts.filter((x) => x.doc !== t.doc));
    const rest = tabsRef.current;
    setActive((a) => (a === t.doc ? (rest[Math.min(i, rest.length - 1)]?.doc ?? null) : a));
    setDirty((m) => without(m, t.doc));
    setOcrByDoc((m) => without(m, t.doc));
    setStartedAt((m) => without(m, t.doc));
    delete revisions.current[t.doc];
  }

  /**
   * Xuất Bản đã che của một tab vào `output`, với Vùng che hiện có lúc bắt
   * đầu. Sửa trong lúc xuất thì tab vẫn là chưa xuất.
   */
  async function exportTab(t: Tab, output: string) {
    const startedRevision = revisions.current[t.doc] ?? 0;
    setExporting({ doc: t.doc, done: 0, total: t.pages.length });
    try {
      await exportRedacted(t.doc, output, exportOptions(exportChoice));
      // Sửa trong lúc đang xuất thì chưa có trong file vừa xuất: vẫn là chưa xuất.
      if ((revisions.current[t.doc] ?? 0) === startedRevision) markSaved(t.doc);
    } finally {
      setExporting(null);
    }
  }

  /**
   * Xuất một tab, gọi qua hàm ổn định (không đổi giữa các lần vẽ) để mỗi tab
   * chỉ vẽ lại khi dữ liệu của chính nó đổi.
   */
  const exportOneRef = useRef(exportOne);
  exportOneRef.current = exportOne;
  const exportDoc = useCallback((doc: DocId) => {
    const t = tabsRef.current.find((x) => x.doc === doc);
    return t ? exportOneRef.current(t) : Promise.resolve(null);
  }, []);

  async function exportOne(t: Tab): Promise<string | null> {
    const output = await save({ defaultPath: await defaultOutputPath(t.path), filters: PDF_FILTER });
    if (!output) return null;
    try {
      await exportTab(t, output);
      return `Đã xuất Bản đã che: ${output}`;
    } catch (e) {
      return `Xuất thất bại: ${e}`;
    }
  }

  /** Xuất mọi tab đã OCR xong vào một thư mục; báo tab bị bỏ qua. */
  async function exportAll() {
    const dir = await open({ directory: true, title: "Chọn thư mục để xuất mọi Bản đã che" });
    if (!dir || Array.isArray(dir)) return;
    const all = tabsRef.current;
    const ready = all.filter((t) => ocrOfRef.current(t).state === "done");
    const skipped = all.filter((t) => ocrOfRef.current(t).state !== "done").map((t) => t.name);
    if (ready.length === 0) return setNotice("Chưa có tab nào OCR xong để xuất.");
    const targets = await Promise.all(ready.map((t) => exportTarget(dir, t.path, exportAllTableFormat)));
    const clashes = targets
      .flatMap((x) => [x, ...(x.table ? [x.table] : [])])
      .filter((x) => x.exists)
      .map((x) => fileName(x.path));
    if (clashes.length > 0) {
      const go = await ask(`Thư mục đã có ${clashes.length} file trùng tên (${clashes.join(", ")}). Ghi đè?`, {
        title: "Xuất tất cả",
        kind: "warning",
      });
      if (!go) return;
    }
    setExportingAll(true);
    const done: string[] = [];
    let tables = 0;
    const failed: string[] = [];
    try {
      for (const [i, t] of ready.entries()) {
        const output = targets[i].path;
        // Hai Tài liệu cùng tên ở hai thư mục khác nhau: không ghi đè lẫn nhau.
        if (done.includes(output)) {
          failed.push(`${t.name}: trùng tên với tab khác`);
          continue;
        }
        setNotice(`Đang xuất ${i + 1}/${ready.length}: ${t.name}…`);
        try {
          await exportTab(t, output);
          done.push(output);
        } catch (e) {
          failed.push(`${t.name}: ${e}`);
          continue;
        }
        const table = targets[i].table;
        if (table) {
          try {
            await exportReferenceTable(t.doc, table.path);
            tables++;
          } catch (e) {
            failed.push(`${t.name} (Bảng đối chiếu): ${e}`);
          }
        }
      }
    } finally {
      setExportingAll(false);
    }
    setNotice(
      [
        `Đã xuất ${done.length} Bản đã che vào ${dir}.`,
        tables > 0 ? `Kèm ${tables} Bảng đối chiếu (chứa Giá trị gốc, cần giữ kín).` : "",
        skipped.length > 0 ? `Bỏ qua (OCR chưa xong hoặc thất bại): ${skipped.join(", ")}.` : "",
        failed.length > 0 ? `Lỗi: ${failed.join("; ")}.` : "",
      ]
        .filter(Boolean)
        .join(" "),
    );
  }

  const busy = exporting !== null || exportingAll;
  const setAutoSuggestSaved = (on: boolean) => {
    setAutoSuggest(on);
    localStorage.setItem(SUGGEST_KEY, on ? "on" : "off");
  };

  return (
    <div className="app">
      <header className="topbar">
        <nav className="doc-tabs" aria-label="Tài liệu đang mở">
          {tabs.map((t) => (
            <TabButton
              key={t.doc}
              tab={t}
              ocr={ocrOf(t)}
              active={t.doc === active}
              dirty={dirty[t.doc] ?? false}
              onSelect={() => setActive(t.doc)}
              onClose={() => void closeTab(t)}
            />
          ))}
          <button
            className="btn btn-ghost btn-icon"
            style={{ alignSelf: "center", flex: "none" }}
            onClick={() => void onOpen()}
            title="Mở Tài liệu PDF (chọn được nhiều; cũng kéo thả được vào cửa sổ)"
            aria-label="Mở Tài liệu"
          >
            <Plus size={18} />
          </button>
        </nav>
        <div className="topbar-actions">
          <button
            className="btn btn-ghost"
            onClick={() => void exportAll()}
            disabled={tabs.length === 0 || busy}
            title={`Xuất Bản đã che của mọi tab đã OCR xong vào một thư mục. Mẫu xuất: ${exportLabel}`}
          >
            <FolderDown size={16} />
            <span className="btn-label">{exportingAll ? "Đang xuất…" : "Xuất tất cả"}</span>
          </button>
          <button
            className="btn btn-ghost btn-icon"
            onClick={() => setSettingsOpen(true)}
            title="Cài đặt: Nhãn che tự nhận diện, Tự đề xuất khi mở, cách che Người, Mẫu xuất, engine OCR"
            aria-label="Cài đặt"
          >
            <Settings size={18} />
          </button>
        </div>
      </header>
      {settingsOpen && (
        <SettingsDialog
          entityTypes={types}
          suggestTypes={suggestTypes}
          onChange={(t) => {
            setSuggestTypes(t);
            saveSuggestTypes(t);
          }}
          suggestSeals={suggestSeals}
          onSuggestSealsChange={(on) => {
            setSuggestSeals(on);
            saveSuggestSeals(on);
          }}
          autoSuggest={autoSuggest}
          onAutoSuggestChange={setAutoSuggestSaved}
          personRedaction={personRedaction}
          onPersonRedactionChange={(style) => {
            setPersonRedaction(style);
            savePersonRedaction(style);
          }}
          exportChoice={exportChoice}
          onExportChoiceChange={(choice) => {
            setExportChoice(choice);
            saveExportChoice(choice);
          }}
          exportAllTableFormat={exportAllTableFormat}
          onExportAllTableFormatChange={(format) => {
            setExportAllTableFormat(format);
            saveExportAllTableFormat(format);
          }}
          ocrEngines={ocrEngineList}
          ocrEngine={effectiveOcrEngine}
          onOcrEngineChange={(e) => {
            setOcrEngine(e);
            saveOcrEngine(e);
          }}
          onClose={() => setSettingsOpen(false)}
        />
      )}
      {notice && (
        <div className="banner banner-warn" role="status">
          <Info size={16} />
          <span className="banner-body" style={{ wordBreak: "break-word" }}>
            {notice}
          </span>
          <button className="btn btn-ghost btn-icon btn-sm" onClick={() => setNotice("")} aria-label="Đóng thông báo">
            <X size={14} />
          </button>
        </div>
      )}
      {tabs.map((t) => (
        <DocumentView
          key={t.doc}
          doc={t.doc}
          path={t.path}
          pages={t.pages}
          active={t.doc === active}
          ocr={ocrOf(t)}
          ocrStartedAt={startedAt[t.doc] ?? 0}
          suggestOnOpen={t.suggestOnOpen}
          types={types}
          suggestTypes={suggestTypes}
          suggestSeals={suggestSeals}
          onChanged={markChanged}
          onSaved={markSaved}
          exporting={busy}
          exportProgress={exporting?.doc === t.doc ? exporting : null}
          exportLabel={exportLabel}
          onExport={exportDoc}
        />
      ))}
      {tabs.length === 0 && (
        <Welcome onOpen={() => void onOpen()} autoSuggest={autoSuggest} onAutoSuggestChange={setAutoSuggestSaved} />
      )}
      {dropping && <div className="drop-overlay">Thả Tài liệu PDF để mở, mỗi Tài liệu một tab</div>}
    </div>
  );
}

/** Màn hình khi chưa mở Tài liệu nào: mở, kéo thả, và ba bước làm việc. */
function Welcome(p: { onOpen(): void; autoSuggest: boolean; onAutoSuggestChange(on: boolean): void }) {
  return (
    <main className="welcome">
      <div className="welcome-card">
        <FileText size={40} strokeWidth={1.5} className="faint" />
        <h1>Mở bản án, cáo trạng để che thông tin cá nhân</h1>
        <p className="muted">Kéo thả Tài liệu PDF scan vào đây, hoặc chọn từ máy. Mở được nhiều Tài liệu cùng lúc.</p>
        <div className="actions" style={{ justifyContent: "center", marginTop: 20, gap: 16 }}>
          <button className="btn btn-primary btn-lg" onClick={p.onOpen}>
            <FolderOpen size={16} />
            Mở Tài liệu PDF…
          </button>
          <label className="switch" title="Tắt khi đánh dấu Dữ liệu chuẩn">
            <input type="checkbox" checked={p.autoSuggest} onChange={(e) => p.onAutoSuggestChange(e.target.checked)} />
            Tự đề xuất khi mở
          </label>
        </div>
        <div className="welcome-steps">
          <div className="welcome-step">
            <b>1. Mở</b>
            Mỗi Tài liệu một tab, được OCR lần lượt.
          </div>
          <div className="welcome-step">
            <b>2. Duyệt</b>
            Soát Thực thể đề xuất; bôi đen chữ hoặc tìm để che thêm.
          </div>
          <div className="welcome-step">
            <b>3. Xuất</b>
            Bản đã che: thông tin đã thay bằng Tên nhãn.
          </div>
        </div>
      </div>
    </main>
  );
}

/** Một tab: trạng thái OCR, tên Tài liệu, dấu chưa xuất, nút đóng. */
function TabButton(p: {
  tab: Tab;
  ocr: Ocr;
  active: boolean;
  dirty: boolean;
  onSelect(): void;
  onClose(): void;
}) {
  return (
    <div className={`doc-tab${p.active ? " active" : ""}`} onAuxClick={(e) => e.button === 1 && p.onClose()}>
      <button
        className="doc-tab-main"
        onClick={p.onSelect}
        aria-current={p.active ? "page" : undefined}
        title={p.tab.path}
      >
        <OcrBadge ocr={p.ocr} />
        <span className="doc-tab-name">{p.tab.name}</span>
        {p.dirty && <span className="dirty-dot" title="Có thay đổi chưa xuất" aria-label="có thay đổi chưa xuất" />}
      </button>
      <button
        className="btn btn-ghost btn-icon btn-sm tab-close"
        onClick={p.onClose}
        aria-label={`Đóng ${p.tab.name}`}
        title="Đóng tab"
      >
        <X size={14} />
      </button>
    </div>
  );
}

/** Trạng thái OCR trên tab: icon, kèm thứ tự chờ hoặc số trang đã xong. */
function OcrBadge({ ocr }: { ocr: Ocr }) {
  const title = {
    idle: "",
    queued: ocr.state === "queued" && ocr.position > 0 ? `Đang chờ OCR (thứ ${ocr.position})` : "Đang chờ OCR",
    running: ocr.state === "running" ? `Đang OCR ${ocr.done}/${ocr.total} trang` : "",
    done: "OCR xong",
    failed: ocr.state === "failed" ? `OCR thất bại: ${ocr.error}` : "",
  }[ocr.state];
  if (ocr.state === "idle") return null;
  return (
    <span className={`ocr-badge ocr-${ocr.state}`} title={title}>
      <OcrStateIcon ocr={ocr} size={14} />
      {ocr.state === "queued" && ocr.position > 0 && ocr.position}
      {ocr.state === "running" && `${ocr.done}/${ocr.total}`}
    </span>
  );
}
