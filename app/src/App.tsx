// Khung app: mở nhiều Tài liệu (chọn nhiều file, kéo thả), mỗi Tài liệu một
// tab; theo dõi hàng đợi OCR; xuất từng tab hoặc tất cả; hỏi lại trước khi
// đóng tab hay đóng app khi còn thay đổi chưa xuất.
import { useCallback, useEffect, useRef, useState } from "react";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { EditableRegion } from "./PageCanvas";
import { DocumentView } from "./DocumentView";
import { ocrFinished, type Ocr } from "./OcrBanner";
import { SettingsDialog, loadSuggestTypes, saveSuggestTypes } from "./SettingsDialog";
import {
  closeDocument,
  defaultOutputPath,
  entityTypes as fetchEntityTypes,
  exportRedacted,
  exportTarget,
  onExportProgress,
  onOcrEvents,
  openDocument,
  type DocId,
  type EntityType,
  type EntityTypeInfo,
  type ExportProgress,
  type OcrQueue,
  type PageInfo,
} from "./engine";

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
  const [regionsByDoc, setRegionsByDoc] = useState<Record<DocId, EditableRegion[]>>({});
  /** Bản mới nhất của `regionsByDoc`: lúc xuất phải lấy đúng Vùng che hiện có. */
  const regionsRef = useRef(regionsByDoc);
  /** Có thay đổi chưa xuất Bản đã che (hay lưu dữ liệu chuẩn). */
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
  /** Các Loại thực thể được tự nhận diện (Cài đặt). */
  const [suggestTypes, setSuggestTypes] = useState<EntityType[]>(loadSuggestTypes);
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
  /** Vùng che vẽ tay đổi cũng là sửa. */
  const updateRegions = useCallback(
    (doc: DocId, update: (rs: EditableRegion[]) => EditableRegion[]) => {
      regionsRef.current = { ...regionsRef.current, [doc]: update(regionsRef.current[doc] ?? []) };
      setRegionsByDoc(regionsRef.current);
      markChanged(doc);
    },
    [markChanged],
  );

  useEffect(() => {
    void fetchEntityTypes().then(setTypes);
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
        const o = await openDocument(path, autoSuggest ? suggestTypes : null);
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
    const picked = await open({ multiple: true, filters: PDF_FILTER });
    if (picked) await openPaths(picked);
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
      const go = await ask(`"${t.name}" còn thay đổi chưa xuất (hay chưa lưu dữ liệu chuẩn). Đóng tab và bỏ các thay đổi?`, {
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
    setRegionsByDoc((m) => without(m, t.doc));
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
    const regions = regionsRef.current[t.doc] ?? [];
    setExporting({ doc: t.doc, done: 0, total: t.pages.length });
    try {
      await exportRedacted(t.doc, regions, output);
      // Sửa trong lúc đang xuất thì chưa có trong file vừa xuất: vẫn là chưa xuất.
      if ((revisions.current[t.doc] ?? 0) === startedRevision) markSaved(t.doc);
    } finally {
      setExporting(null);
    }
  }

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
    const targets = await Promise.all(ready.map((t) => exportTarget(dir, t.path)));
    const clashes = targets.filter((x) => x.exists).map((x) => fileName(x.path));
    if (clashes.length > 0) {
      const go = await ask(`Thư mục đã có ${clashes.length} file trùng tên (${clashes.join(", ")}). Ghi đè?`, {
        title: "Xuất tất cả",
        kind: "warning",
      });
      if (!go) return;
    }
    setExportingAll(true);
    const done: string[] = [];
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
        }
      }
    } finally {
      setExportingAll(false);
    }
    setNotice(
      [
        `Đã xuất ${done.length} Bản đã che vào ${dir}.`,
        skipped.length > 0 ? `Bỏ qua (OCR chưa xong hoặc thất bại): ${skipped.join(", ")}.` : "",
        failed.length > 0 ? `Lỗi: ${failed.join("; ")}.` : "",
      ]
        .filter(Boolean)
        .join(" "),
    );
  }

  const busy = exporting !== null || exportingAll;

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100vh", fontFamily: "system-ui, sans-serif" }}>
      <header style={{ display: "flex", gap: 8, alignItems: "center", padding: 8, borderBottom: "1px solid #ddd" }}>
        <button onClick={() => void onOpen()} title="Chọn một hoặc nhiều PDF; cũng có thể kéo thả vào cửa sổ">
          Mở Tài liệu…
        </button>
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
          onClick={() => void exportAll()}
          disabled={tabs.length === 0 || busy}
          title="Xuất Bản đã che của mọi tab đã OCR xong vào một thư mục"
        >
          {exportingAll ? "Đang xuất tất cả…" : "Xuất tất cả…"}
        </button>
        <button
          onClick={() => setSettingsOpen(true)}
          style={{ marginLeft: "auto" }}
          title="Chọn các Loại thực thể được tự nhận diện"
        >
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
      {tabs.length > 0 && (
        <nav style={{ display: "flex", overflowX: "auto", background: "#f1f5f9", borderBottom: "1px solid #ddd" }}>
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
        </nav>
      )}
      {notice && (
        <div
          style={{
            display: "flex",
            gap: 8,
            padding: "4px 8px",
            fontSize: 13,
            background: "#fffbeb",
            borderBottom: "1px solid #fde68a",
          }}
        >
          <span style={{ flex: 1, wordBreak: "break-all" }}>{notice}</span>
          <button onClick={() => setNotice("")} title="Đóng" style={{ border: "none", background: "none" }}>
            ×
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
          ocrStartedAt={startedAt[t.doc] ?? Date.now()}
          suggestOnOpen={t.suggestOnOpen}
          types={types}
          suggestTypes={suggestTypes}
          regions={regionsByDoc[t.doc] ?? []}
          setRegions={updateRegions}
          onChanged={markChanged}
          onSaved={markSaved}
          exporting={busy}
          exportProgress={exporting?.doc === t.doc ? exporting : null}
          onExport={() => exportOne(t)}
        />
      ))}
      {tabs.length === 0 && (
        <p style={{ textAlign: "center", color: "#666", padding: 24 }}>
          Mở một hoặc nhiều Tài liệu PDF scan (hoặc kéo thả vào đây); mỗi Tài liệu mở thành một tab và được OCR lần
          lượt. Khi OCR xong: bôi đen chữ trên trang để che, hoặc tìm để che hàng loạt; giữ Shift và kéo để vẽ Vùng che.
          Rồi xuất Bản đã che.
        </p>
      )}
      {dropping && (
        <div
          style={{
            position: "fixed",
            inset: 0,
            background: "rgba(37,99,235,0.12)",
            border: "3px dashed #2563eb",
            display: "grid",
            placeItems: "center",
            fontSize: 20,
            color: "#1e3a8a",
            pointerEvents: "none",
            zIndex: 200,
          }}
        >
          Thả Tài liệu PDF để mở, mỗi Tài liệu một tab
        </div>
      )}
    </div>
  );
}

/** Một tab: tên Tài liệu, trạng thái OCR, dấu chưa xuất, nút đóng. */
function TabButton(p: {
  tab: Tab;
  ocr: Ocr;
  active: boolean;
  dirty: boolean;
  onSelect(): void;
  onClose(): void;
}) {
  return (
    <div
      onClick={p.onSelect}
      title={p.tab.path}
      style={{
        display: "flex",
        alignItems: "center",
        gap: 6,
        padding: "4px 8px",
        fontSize: 13,
        cursor: "pointer",
        whiteSpace: "nowrap",
        borderRight: "1px solid #ddd",
        background: p.active ? "white" : undefined,
        fontWeight: p.active ? 600 : undefined,
      }}
    >
      <OcrBadge ocr={p.ocr} />
      <span style={{ maxWidth: 220, overflow: "hidden", textOverflow: "ellipsis" }}>{p.tab.name}</span>
      {p.dirty && (
        <span title="Có thay đổi chưa xuất" style={{ color: "#b45309" }}>
          ●
        </span>
      )}
      <button
        onClick={(e) => {
          e.stopPropagation();
          p.onClose();
        }}
        title="Đóng tab"
        style={{ border: "none", background: "none", padding: 0, cursor: "pointer" }}
      >
        ×
      </button>
    </div>
  );
}

function OcrBadge({ ocr }: { ocr: Ocr }) {
  switch (ocr.state) {
    case "queued":
      return (
        <span title={ocr.position > 0 ? `Đang chờ OCR (thứ ${ocr.position})` : "Đang chờ OCR"} style={{ color: "#64748b" }}>
          ⏳{ocr.position > 0 ? ocr.position : ""}
        </span>
      );
    case "running":
      return (
        <span title="Đang OCR" style={{ display: "flex", alignItems: "center", gap: 4, color: "#1d4ed8" }}>
          <span className="spinner" />
          {ocr.done}/{ocr.total}
        </span>
      );
    case "done":
      return (
        <span title="OCR xong" style={{ color: "#16a34a" }}>
          ✓
        </span>
      );
    case "failed":
      return (
        <span title={`OCR thất bại: ${ocr.error}`} style={{ color: "#b91c1c" }}>
          ✗
        </span>
      );
    default:
      return null;
  }
}
