// Khung app: màn danh sách Hồ sơ; mở một Hồ sơ thì mỗi Tài liệu một tab dùng
// chung Thực thể. Mọi thay đổi tự lưu vào kho nên đóng tab, đóng app không hỏi
// lại; trạng thái xuất hiện trên từng tab và từng dòng Hồ sơ.
import { useCallback, useEffect, useRef, useState } from "react";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { Check, ChevronLeft, FolderDown, Pencil, Plus, Settings, X } from "lucide-react";
import { CaseList, CaseNameInput } from "./CaseList";
import { DocumentView } from "./DocumentView";
import { OcrStateIcon, ocrFinished, type Ocr } from "./OcrBanner";
import { SettingsDialog, loadOcrEngine, saveOcrEngine, usableOcrEngine } from "./SettingsDialog";
import {
  addCaseDocuments,
  caseView,
  closeDocument,
  defaultOutputPath,
  entityTypes as fetchEntityTypes,
  exportRedacted,
  exportReferenceTable,
  exportStatus,
  exportTarget,
  tabUncertainCounts,
  lastExportDir,
  onExportProgress,
  ocrEngines as fetchOcrEngines,
  onOcrEvents,
  openCase,
  openDocuments,
  pickPdfs,
  fetchCaseWanted,
  addCaseWanted,
  removeCaseWanted,
  removeCaseDocument,
  renameCase,
  type TabId,
  type EntityTypeInfo,
  type ExportProgress,
  type ExportStatus,
  type OcrChoice,
  type OcrEngineInfo,
  type OcrQueue,
  type OpenedCase,
  type PageInfo,
  type PersonRedaction,
  type StoredCaseId,
  type TableFormat,
  type WantedPersonView,
} from "./engine";
import { baseName, safeStem } from "./paths";
import type { MentionRef } from "./engine";
import { type ExportChoice, exportChoiceLabel, exportOptions, loadExportChoice, saveExportChoice } from "./exportPresets";
import { loadPersonRedaction, savePersonRedaction } from "./personRedaction";
import { loadExportAllTableFormat, saveExportAllTableFormat, TABLE_FORMATS } from "./referenceTable";
import { needsReviewCount } from "./NeedsReview";
import { WantedList } from "./WantedList";

const PDF_FILTER = [{ name: "PDF", extensions: ["pdf"] }];

/** Một tab: một Tài liệu của Hồ sơ đang mở. */
interface CaseTab {
  doc: TabId;
  /** Tài liệu của tab trong Hồ sơ dùng chung. */
  engineDoc: number;
  path: string;
  name: string;
  pages: PageInfo[];
}

type Screen =
  | { kind: "list" }
  | { kind: "case"; caseId: StoredCaseId; name: string; tabs: CaseTab[]; active: TabId | null };


/** Bỏ khoá `doc` khỏi một bảng theo tab. */
function without<T>(m: Record<TabId, T>, doc: TabId): Record<TabId, T> {
  const rest = { ...m };
  delete rest[doc];
  return rest;
}

export function App() {
  const [screen, setScreen] = useState<Screen>({ kind: "list" });
  const screenRef = useRef(screen);
  screenRef.current = screen;
  const [ocrByDoc, setOcrByDoc] = useState<Record<TabId, Ocr>>({});
  const [queue, setQueue] = useState<OcrQueue>({ running: null, waiting: [] });
  const [startedAt, setStartedAt] = useState<Record<TabId, number>>({});
  /** Trạng thái xuất từng tab: Chưa xuất / Đã xuất / Đã sửa sau lần xuất. */
  const [exportByTab, setExportByTab] = useState<Record<TabId, ExportStatus>>({});
  /** Đếm số lần sửa từng tab, để biết có sửa gì trong lúc đang xuất không. */
  const revisions = useRef<Record<TabId, number>>({});
  /** Nhảy tới từ tab khác (bấm Lần nhắc ở Tài liệu khác). */
  const [jump, setJump] = useState<{ doc: TabId; casePage: number; mention: MentionRef | null } | null>(null);
  /** Số chỗ Chưa chắc của từng tab (tính trên Tài liệu của tab đó). */
  const [docUncertain, setDocUncertain] = useState<Record<TabId, number>>({});
  /** Tải lại màn Duyệt sau khi Hồ sơ đổi từ tab khác (thêm/gỡ Tài liệu, Hoàn tác chung). */
  const [revByDoc, setRevByDoc] = useState<Record<TabId, number>>({});
  const [exporting, setExporting] = useState<ExportProgress | null>(null);
  const [exportingAll, setExportingAll] = useState(false);
  /** Thông báo chung (mở lỗi, kết quả "Xuất tất cả"). */
  const [notice, setNotice] = useState("");
  /** Người chờ của Hồ sơ đang mở mà chưa có Tài liệu nào (không có tab). */
  const [caseWanted, setCaseWanted] = useState<WantedPersonView[]>([]);
  /** Hồ sơ đã tải danh sách chờ: không tải lại khi vẽ lại. */
  const wantedCaseRef = useRef<StoredCaseId | null>(null);
  const [dropping, setDropping] = useState(false);
  const [types, setTypes] = useState<EntityTypeInfo[]>([]);
  const [ocrEngineList, setOcrEngineList] = useState<OcrEngineInfo[]>([]);
  const [ocrEngine, setOcrEngine] = useState<OcrChoice>(loadOcrEngine);
  /** Cách che Người cho Hồ sơ mới (Cài đặt). */
  const [personRedaction, setPersonRedaction] = useState<PersonRedaction>(loadPersonRedaction);
  /** Mẫu xuất cho mọi lần xuất (Cài đặt). */
  const [exportChoice, setExportChoice] = useState<ExportChoice>(loadExportChoice);
  const exportLabel = exportChoiceLabel(exportChoice);
  /** Bảng đối chiếu xuất kèm khi Xuất tất cả (Cài đặt); `null`: không kèm. */
  const [exportAllTableFormat, setExportAllTableFormat] = useState<TableFormat | null>(loadExportAllTableFormat);
  const [settingsOpen, setSettingsOpen] = useState(false);
  /** Đổi tên Hồ sơ đang mở. */
  const [renamingCase, setRenamingCase] = useState(false);

  /** Tải lại trạng thái xuất của một tab (sau mỗi thay đổi, OCR xong, xuất xong). */
  const refreshExport = useCallback((doc: TabId) => {
    void exportStatus(doc).then(
      (s) => setExportByTab((m) => ({ ...m, [doc]: s })),
      () => {},
    );
  }, []);

  /** Tải lại số chỗ Chưa chắc của mọi tab trong Hồ sơ chứa tab `doc`. */
  const refreshUncertain = useCallback((doc: TabId) => {
    void tabUncertainCounts(doc).then(
      (rows) => {
        const sc = screenRef.current;
        if (sc.kind !== "case") return;
        const byEngine = new Map(rows.map((r) => [r.engine_doc, r.count]));
        setDocUncertain((m) => {
          const next = { ...m };
          for (const t of sc.tabs) {
            const c = byEngine.get(t.engineDoc);
            if (c !== undefined) next[t.doc] = c;
          }
          return next;
        });
      },
      () => {},
    );
  }, []);

  const markChanged = useCallback(
    (doc: TabId) => {
      revisions.current[doc] = (revisions.current[doc] ?? 0) + 1;
      refreshExport(doc);
      refreshUncertain(doc);
    },
    [refreshExport, refreshUncertain],
  );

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
      (f) => {
        setOcrByDoc((m) => ({ ...m, [f.doc]: f.error ? { state: "failed", error: f.error } : { state: "done" } }));
        if (!f.error) {
          refreshExport(f.doc);
          refreshUncertain(f.doc);
          const sc = screenRef.current;
          if (sc.kind === "case") {
            const t = sc.tabs.find((x) => x.doc === f.doc);
            if (t) setRevByDoc((m) => ({ ...m, [f.doc]: (m[f.doc] ?? 0) + 1 }));
          }
        }
      },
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
  function ocrOf(t: CaseTab): Ocr {
    const known = ocrByDoc[t.doc];
    if (known && (ocrFinished(known) || known.state === "running")) return known;
    if (queue.running === t.doc) return { state: "running", done: 0, total: t.pages.length };
    return { state: "queued", position: queue.waiting.indexOf(t.doc) + 1 };
  }
  /** `ocrOf` của lần vẽ mới nhất, cho việc chạy sau hộp thoại (OCR có thể vừa xong). */
  const ocrOfRef = useRef(ocrOf);
  ocrOfRef.current = ocrOf;

  /** Engine OCR sẽ dùng cho Hồ sơ mở từ giờ. */
  const effectiveOcrEngine = usableOcrEngine(ocrEngine, ocrEngineList);

  /** Vào màn Hồ sơ với các tab vừa mở. */
  function showCase(opened: OpenedCase, active?: TabId | null) {
    setScreen({
      kind: "case",
      caseId: opened.case,
      name: opened.name,
      tabs: opened.tabs.map((t) => ({ doc: t.doc, engineDoc: t.engine_doc, path: t.name, name: t.name, pages: t.pages })),
      active: active !== undefined ? active : (opened.tabs[0]?.doc ?? null),
    });
    for (const t of opened.tabs) refreshExport(t.doc);
    for (const t of opened.tabs) {
      // Tài liệu đã OCR xong từ trước (mở Hồ sơ cũ): backend không chạy OCR
      // nên không có sự kiện ocr-finished — đánh dấu xong ngay. Giữ nguyên
      // trạng thái đã biết (tab mở sẵn mà OCR còn đang chạy).
      if (!t.needs_ocr) setOcrByDoc((m) => (m[t.doc] ? m : { ...m, [t.doc]: { state: "done" } }));
    }
    if (opened.tabs[0]) refreshUncertain(opened.tabs[0].doc);
  }

  // Hồ sơ chưa có Tài liệu nào (không có tab): tải danh sách chờ để ghi tên
  // trước; quay lại trạng thái này thì tải lại (danh sách tab kia có thể đổi).
  useEffect(() => {
    if (screen.kind !== "case" || screen.tabs.length > 0) {
      wantedCaseRef.current = null;
      return;
    }
    if (wantedCaseRef.current === screen.caseId) return;
    wantedCaseRef.current = screen.caseId;
    void fetchCaseWanted(screen.caseId).then(setCaseWanted).catch((e) => setNotice(`Không tải được danh sách chờ: ${e}`));
  }, [screen]);

  /** Ghi/bỏ người chờ khi Hồ sơ chưa có Tài liệu nào. */
  async function addWantedToCase(name: string, role: string | null) {
    const sc = screenRef.current;
    if (sc.kind !== "case") return;
    try {
      setCaseWanted(await addCaseWanted(sc.caseId, name, role));
    } catch (e) {
      setNotice(`Không ghi được: ${e}`);
    }
  }
  async function removeWantedFromCase(name: string) {
    const sc = screenRef.current;
    if (sc.kind !== "case") return;
    try {
      setCaseWanted(await removeCaseWanted(sc.caseId, name));
    } catch (e) {
      setNotice(`Không bỏ được: ${e}`);
    }
  }

  /**
   * Mở các PDF thành một Hồ sơ mới (tên lấy theo file đầu tiên).
   */
  async function openCaseFromPaths(paths: string[]) {
    try {
      showCase(await openDocuments(paths, effectiveOcrEngine, personRedaction));
    } catch (e) {
      setNotice(`Không mở được: ${e}`);
    }
  }
  const openCaseRef = useRef(openCaseFromPaths);
  openCaseRef.current = openCaseFromPaths;

  /** Mở một Hồ sơ đã lưu: mỗi Tài liệu một tab. */
  async function openStoredCase(id: StoredCaseId) {
    try {
      const opened = await openCase(id, effectiveOcrEngine);
      showCase(opened);
    } catch (e) {
      setNotice(`Không mở được Hồ sơ: ${e}`);
    }
  }

  /** Thêm Tài liệu vào Hồ sơ đang mở; PDF đã có thì chuyển sang tab của nó. */
  async function addPathsToCase(paths: string[]) {
    const sc = screenRef.current;
    if (sc.kind !== "case") return openCaseFromPaths(paths);
    const caseId = sc.caseId;
    try {
      const opened = await addCaseDocuments(caseId, paths, effectiveOcrEngine);
      setScreen((prev) => {
        if (prev.kind !== "case" || prev.caseId !== caseId) return prev;
        const have = new Set(prev.tabs.map((t) => t.doc));
        const merged = [...prev.tabs];
        for (const t of opened.tabs) {
          if (!have.has(t.doc)) {
            merged.push({ doc: t.doc, engineDoc: t.engine_doc, path: t.name, name: t.name, pages: t.pages });
            refreshExport(t.doc);
          }
        }
        // Về tab đầu tiên trong đợt thêm (mới hoặc đã có).
        return { ...prev, tabs: merged, active: opened.tabs[0]?.doc ?? prev.active };
      });
      // Thêm Tài liệu có thể đổi Tên nhãn: tải lại mọi tab.
      for (const t of opened.tabs) {
        setRevByDoc((m) => ({ ...m, [t.doc]: (m[t.doc] ?? 0) + 1 }));
      }
    } catch (e) {
      setNotice(`Không thêm được Tài liệu: ${e}`);
    }
  }

  /** Đóng các tab backend rồi về màn danh sách (mọi thứ đã tự lưu, không hỏi). */
  async function backToList() {
    const sc = screenRef.current;
    if (sc.kind === "case") {
      for (const t of sc.tabs) {
        try {
          await closeDocument(t.doc);
        } catch {
          // Tab có thể đã mất khi Xoá Hồ sơ từ chỗ khác: cứ về danh sách.
        }
      }
    }
    setScreen({ kind: "list" });
    setNotice("");
  }

  /** Bấm Lần nhắc ở Tài liệu khác: chuyển sang tab của nó, tới đúng trang. */
  function goToDoc(engineDoc: number, casePage: number, mention: MentionRef | null) {
    const sc = screenRef.current;
    if (sc.kind !== "case") return;
    const t = sc.tabs.find((x) => x.engineDoc === engineDoc);
    if (!t) return;
    setJump({ doc: t.doc, casePage, mention });
    if (t.doc !== sc.active) setScreen({ ...sc, active: t.doc });
  }

  /** Hoàn tác / Làm lại đổi Tài liệu khác: chuyển sang tab đầu tiên đổi theo. */
  function onReviewChanged(changed: TabId[]) {
    const sc = screenRef.current;
    if (sc.kind !== "case" || changed.length === 0) return;
    if (sc.active !== null && changed.includes(sc.active)) return;
    setScreen({ ...sc, active: changed[0] });
  }

  /** Gỡ Tài liệu khỏi Hồ sơ: hỏi lại (không Hoàn tác được, Tên nhãn có thể đánh
   * số lại, file gốc không bị xoá). */
  async function removeTab(t: CaseTab) {
    const sc = screenRef.current;
    if (sc.kind !== "case") return;
    const go = await ask(
      `Gỡ "${t.name}" khỏi Hồ sơ "${sc.name}"? Không Hoàn tác được, Tên nhãn có thể đánh số lại; file PDF gốc trên máy không bị xoá.`,
      { title: "Gỡ Tài liệu", kind: "warning", okLabel: "Gỡ", cancelLabel: "Giữ lại" },
    );
    if (!go) return;
    try {
      await removeCaseDocument(t.doc);
    } catch (e) {
      setNotice(`Không gỡ được: ${e}`);
      return;
    }
    const rest = sc.tabs.filter((x) => x.doc !== t.doc);
    setOcrByDoc((m) => without(m, t.doc));
    setStartedAt((m) => without(m, t.doc));
    setExportByTab((m) => without(m, t.doc));
    setDocUncertain((m) => without(m, t.doc));
    delete revisions.current[t.doc];
    if (rest.length === 0) {
      setScreen({ ...sc, tabs: rest, active: null });
      return;
    }
    const i = sc.tabs.findIndex((x) => x.doc === t.doc);
    const active = sc.active === t.doc ? (rest[Math.min(i, rest.length - 1)]?.doc ?? null) : sc.active;
    // Trang Hồ sơ đánh số lại: tải lại màn Duyệt mọi tab còn lại.
    setRevByDoc((m) => Object.fromEntries(rest.map((x) => [x.doc, (m[x.doc] ?? 0) + 1])));
    setScreen({ ...sc, tabs: rest, active });
  }

  async function onPickAdd() {
    const picked = await pickPdfs();
    if (!picked || picked.length === 0) return;
    const sc = screenRef.current;
    if (sc.kind !== "case") await openCaseRef.current(picked);
    else await addPathsToCase(picked);
  }

  // Kéo thả PDF: màn danh sách thì tạo Hồ sơ mới, màn Hồ sơ thì thêm Tài liệu.
  useEffect(() => {
    const unlisten = getCurrentWebview().onDragDropEvent((e) => {
      if (e.payload.type === "enter" || e.payload.type === "over") return setDropping(true);
      setDropping(false);
      if (e.payload.type === "drop") {
        const pdfs = e.payload.paths.filter((p) => p.toLowerCase().endsWith(".pdf"));
        if (pdfs.length > 0) {
          const sc = screenRef.current;
          void (sc.kind === "case" ? addPathsToCase(pdfs) : openCaseRef.current(pdfs));
        } else setNotice("Chỉ mở được Tài liệu PDF.");
      }
    });
    return () => void unlisten.then((u) => u());
  }, []);

  /**
   * Xuất Bản đã che của một tab vào `output`, với Vùng che hiện có lúc bắt
   * đầu. Sửa trong lúc xuất thì tab vẫn là chưa xuất.
   */
  async function exportTab(t: CaseTab, output: string) {
    const startedRevision = revisions.current[t.doc] ?? 0;
    setExporting({ doc: t.doc, done: 0, total: t.pages.length });
    try {
      await exportRedacted(t.doc, output, exportOptions(exportChoice));
      // Sửa trong lúc đang xuất thì chưa có trong file vừa xuất: vẫn là chưa xuất.
      if ((revisions.current[t.doc] ?? 0) === startedRevision) {
        refreshExport(t.doc);
        refreshUncertain(t.doc);
      }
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
  const exportDoc = useCallback((doc: TabId) => {
    const sc = screenRef.current;
    if (sc.kind !== "case") return Promise.resolve(null);
    const t = sc.tabs.find((x) => x.doc === doc);
    return t ? exportOneRef.current(t) : Promise.resolve(null);
  }, []);

  async function exportOne(t: CaseTab): Promise<string | null> {
    const output = await save({ defaultPath: await defaultOutputPath(t.path), filters: PDF_FILTER });
    if (!output) return null;
    try {
      await exportTab(t, output);
      return `Đã xuất Bản đã che: ${output}`;
    } catch (e) {
      return `Xuất thất bại: ${e}`;
    }
  }

  /** Xuất mọi tab của Hồ sơ đang mở vào một thư mục; báo tab bị bỏ qua. */
  async function exportAll() {
    const sc = screenRef.current;
    if (sc.kind !== "case") return;
    const all = sc.tabs;
    const ready = all.filter((t) => ocrOfRef.current(t).state === "done");
    const skipped = all.filter((t) => ocrOfRef.current(t).state !== "done").map((t) => t.name);
    if (ready.length === 0) return setNotice("Chưa có Tài liệu nào OCR xong để xuất.");
    // Tài liệu còn chỗ Chưa chắc: hỏi một lần trước khi chọn thư mục.
    const counts = await Promise.all(ready.map(async (t) => needsReviewCount((await caseView(t.doc)).entities)));
    const unsure = ready.flatMap((t, i) => (counts[i] > 0 ? [`${t.name} (${counts[i]})`] : []));
    if (unsure.length > 0) {
      const go = await ask(
        `Còn chỗ chưa chắc là của ai ở: ${unsure.join(", ")}. Các chỗ này vẫn được che, nhưng có thể sai Tên nhãn. Vẫn xuất tất cả?`,
        { title: "Còn chỗ chưa chắc", kind: "warning", okLabel: "Vẫn xuất", cancelLabel: "Huỷ" },
      );
      if (!go) return;
    }
    const lastDir = await lastExportDir(sc.caseId).catch(() => null);
    const dir = await open({ directory: true, defaultPath: lastDir ?? undefined, title: "Chọn thư mục để xuất mọi Bản đã che" });
    if (!dir || Array.isArray(dir)) return;
    const targets = await Promise.all(ready.map((t) => exportTarget(dir, t.path, null)));
    // Bảng đối chiếu xuất một file cho cả Hồ sơ (nội dung đã bao mọi Tài liệu),
    // đặt theo tên Hồ sơ.
    let table: { path: string; exists: boolean } | null = null;
    if (exportAllTableFormat) {
      const ext = TABLE_FORMATS.find((f) => f.id === exportAllTableFormat)?.extension ?? "xlsx";
      const probe = await exportTarget(dir, `${safeStem(sc.name)}.pdf`, exportAllTableFormat);
      table = probe.table ?? { path: `${dir}/${safeStem(sc.name)}_doi-chieu.${ext}`, exists: false };
    }
    const clashes = [...targets, ...(table ? [table] : [])].filter((x) => x.exists).map((x) => baseName(x.path));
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
      }
      if (table && exportAllTableFormat) {
        try {
          await exportReferenceTable(ready[0].doc, table.path);
          tables++;
        } catch (e) {
          failed.push(`Bảng đối chiếu: ${e}`);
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

  return (
    <div className="app">
      {screen.kind === "list" ? (
        <CaseList onOpenFiles={(p) => void openCaseFromPaths(p)} onOpenCase={(id) => void openStoredCase(id)} />
      ) : (
        <>
          <header className="topbar">
            <button className="btn btn-ghost" onClick={() => void backToList()} title="Về màn danh sách Hồ sơ">
              <ChevronLeft size={16} />
              <span className="btn-label">Hồ sơ</span>
            </button>
            {renamingCase ? (
              <CaseNameInput
                initial={screen.name}
                onCommit={(n) => {
                  setRenamingCase(false);
                  if (!n.trim() || n === screen.name) return;
                  renameCase(screen.caseId, n.trim())
                    .then(() => setScreen({ ...screenRef.current as Extract<Screen, { kind: "case" }>, name: n.trim() }))
                    .catch((e) => setNotice(`Không đổi được tên: ${e}`));
                }}
                onCancel={() => setRenamingCase(false)}
              />
            ) : (
              <button
                className="btn btn-ghost case-name"
                onClick={() => setRenamingCase(true)}
                title="Đổi tên Hồ sơ"
                aria-label={`Đổi tên Hồ sơ ${screen.name}`}
              >
                <span className="case-name-text">{screen.name}</span>
                <Pencil size={13} className="faint" />
              </button>
            )}
            <nav className="doc-tabs" aria-label="Tài liệu trong Hồ sơ">
              {screen.tabs.map((t) => (
                <TabButton
                  key={t.doc}
                  tab={t}
                  ocr={ocrOf(t)}
                  exportStatus={exportByTab[t.doc] ?? null}
                  uncertain={docUncertain[t.doc] ?? 0}
                  active={t.doc === screen.active}
                  onSelect={() => setScreen({ ...screen, active: t.doc })}
                  onRemove={() => void removeTab(t)}
                />
              ))}
              <button
                className="btn btn-ghost btn-icon"
                style={{ alignSelf: "center", flex: "none" }}
                onClick={() => void onPickAdd()}
                title="Thêm Tài liệu vào Hồ sơ (cũng kéo thả được vào cửa sổ)"
                aria-label="Thêm Tài liệu"
              >
                <Plus size={18} />
              </button>
            </nav>
            <div className="topbar-actions">
              <button
                className="btn btn-ghost"
                onClick={() => void exportAll()}
                disabled={screen.tabs.length === 0 || busy}
                title={`Xuất Bản đã che của mọi Tài liệu đã OCR xong vào một thư mục. Mẫu xuất: ${exportLabel}`}
              >
                <FolderDown size={16} />
                <span className="btn-label">{exportingAll ? "Đang xuất…" : "Xuất tất cả"}</span>
              </button>
              <button
                className="btn btn-ghost btn-icon"
                onClick={() => setSettingsOpen(true)}
                title="Cài đặt: cách che Người, Mẫu xuất, engine OCR"
                aria-label="Cài đặt"
              >
                <Settings size={18} />
              </button>
            </div>
          </header>
          {screen.tabs.length === 0 ? (
            <main className="welcome">
              <div className="welcome-card">
                <p className="muted">Hồ sơ chưa có Tài liệu nào.</p>
                <div className="actions" style={{ justifyContent: "center", marginTop: 12 }}>
                  <button className="btn btn-primary" onClick={() => void onPickAdd()}>
                    <Plus size={16} />
                    Thêm Tài liệu…
                  </button>
                </div>
                <p className="hint">Hoặc kéo thả PDF vào cửa sổ.</p>
              </div>
              <div className="welcome-card" style={{ marginTop: 16, textAlign: "left" }}>
                <p className="muted" style={{ textAlign: "center", marginBottom: 4 }}>
                  Biết trước ai liên quan? Ghi tên để chờ — thêm Tài liệu nhắc tới thì tự che.
                </p>
                <WantedList
                  wanted={caseWanted}
                  onAdd={(name, role) => void addWantedToCase(name, role)}
                  onRemove={(name) => void removeWantedFromCase(name)}
                />
              </div>
            </main>
          ) : (
            screen.tabs.map((t) => (
              <DocumentView
                key={t.doc}
                doc={t.doc}
                engineDoc={t.engineDoc}
                pendingJump={jump?.doc === t.doc ? jump : null}
                onJumpDone={() => setJump(null)}
                onGoToDoc={goToDoc}
                onReviewChanged={onReviewChanged}
                path={t.path}
                pages={t.pages}
                active={t.doc === screen.active}
                ocr={ocrOf(t)}
                ocrStartedAt={startedAt[t.doc] ?? 0}
                types={types}
                onChanged={markChanged}
                onSaved={() => {}}
                refreshKey={revByDoc[t.doc] ?? 0}
                exporting={busy}
                exportProgress={exporting?.doc === t.doc ? exporting : null}
                exportLabel={exportLabel}
                onExport={exportDoc}
              />
            ))
          )}
        </>
      )}
      {settingsOpen && (
        <SettingsDialog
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
          <span className="banner-body" style={{ wordBreak: "break-word" }}>
            {notice}
          </span>
          <button className="btn btn-ghost btn-icon btn-sm" onClick={() => setNotice("")} aria-label="Đóng thông báo">
            <X size={14} />
          </button>
        </div>
      )}
      {dropping && (
        <div className="drop-overlay">
          {screen.kind === "case" ? "Thả Tài liệu PDF để thêm vào Hồ sơ" : "Thả Tài liệu PDF để tạo Hồ sơ mới"}
        </div>
      )}
    </div>
  );
}

/** Một tab: trạng thái OCR, tên Tài liệu, trạng thái xuất, nút gỡ khỏi Hồ sơ. */
function TabButton(p: {
  tab: CaseTab;
  ocr: Ocr;
  exportStatus: ExportStatus | null;
  uncertain: number;
  active: boolean;
  onSelect(): void;
  onRemove(): void;
}) {
  return (
    <div className={`doc-tab${p.active ? " active" : ""}`} onAuxClick={(e) => e.button === 1 && p.onRemove()}>
      <button
        className="doc-tab-main"
        onClick={p.onSelect}
        aria-current={p.active ? "page" : undefined}
        title={p.tab.path}
      >
        <OcrBadge ocr={p.ocr} />
        <span className="doc-tab-name">{p.tab.name}</span>
        {p.uncertain > 0 && (
          <span className="badge badge-uncertain" title={`${p.uncertain} chỗ chưa chắc là của ai`}>
            ⚠ {p.uncertain}
          </span>
        )}
        <ExportDot status={p.exportStatus} />
      </button>
      <button
        className="btn btn-ghost btn-icon btn-sm tab-close"
        onClick={p.onRemove}
        aria-label={`Gỡ ${p.tab.name} khỏi Hồ sơ`}
        title="Gỡ khỏi Hồ sơ"
      >
        <X size={14} />
      </button>
    </div>
  );
}

/** Chấm trạng thái xuất: Chưa xuất / Đã xuất / Đã sửa sau lần xuất. */
function ExportDot(p: { status: ExportStatus | null }) {
  const s = p.status;
  if (!s || !s.exported)
    return <span className="export-dot export-none" title="Chưa xuất Bản đã che" aria-label="chưa xuất" />;
  if (s.modified_since_export)
    return <span className="dirty-dot" title="Đã sửa sau lần xuất" aria-label="đã sửa sau lần xuất" />;
  return (
    <span className="export-dot export-done" title="Đã xuất Bản đã che" aria-label="đã xuất">
      <Check size={11} />
    </span>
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
