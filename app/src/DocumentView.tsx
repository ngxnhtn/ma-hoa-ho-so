// Màn Duyệt của một Tài liệu (một tab). Thanh công cụ: lịch sử và công cụ bên
// trái, điều hướng ở giữa, Xuất bên phải. Còn chỗ Chưa chắc thì dải cảnh báo
// ngay dưới thanh công cụ, bấm để mở thẻ Chưa chắc ở cột phải và duyệt từng
// chỗ (trang nhảy theo câu hỏi). Giữa: trang đang xem. Cột phải (kéo
// mép trái để đổi bề rộng): Vùng che vẽ tay đang chọn, rồi hai thẻ Thực thể và
// Tìm để che. Mọi tab của cùng một Hồ sơ dùng chung Thực thể, Lần nhắc và lịch
// sử Hoàn tác; tab bị ẩn giữ nguyên trạng thái nhưng bỏ ảnh trang khỏi bộ nhớ.
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ask } from "@tauri-apps/plugin-dialog";
import {
  ChevronLeft,
  ChevronRight,
  Ellipsis,
  Eraser,
  FileDown,
  LoaderCircle,
  Search,
  Sparkles,
  SquareDashed,
  Tags,
  TextCursor,
  TriangleAlert,
  Redo2,
  Undo2,
  Users,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import { Menu } from "./Menu";
import { PageCanvas } from "./PageCanvas";
import { SearchPanel, type SearchRequest } from "./SearchPanel";
import { EntityPanel, type Chip } from "./EntityPanel";
import { WantedList } from "./WantedList";
import { redactionColor } from "./redactionColors";
import { MOD_KEY, SHIFT_KEY } from "./platform";
import { SelectionPanel } from "./SelectionPanel";
import { GroundTruthMenuItems, MARKING_HINT } from "./GroundTruthMenu";
import { ReferenceTableMenuItems } from "./ReferenceTableMenu";
import { PageImages } from "./pageImages";
import { TextLayer, type TextSelection } from "./TextLayer";
import { setSidebarWidth, SIDEBAR_MIN } from "./sidePrefs";
import { NeedsReviewRibbon, NeedsReviewWizard, mentionKey, needsReviewItems, type Choice } from "./NeedsReview";
import { SelectionMenu } from "./SelectionMenu";
import { OcrBanner, ocrFinished, type Ocr } from "./OcrBanner";
import { SuggestDialog } from "./SuggestDialog";
import {
  addManualRegion,
  addMentions,
  attachManualRegion,
  caseView,
  clear,
  removeEntity,
  removeMention,
  mergeEntities,
  splitEntity,
  moveMention,
  findEntities,
  pageWords,
  redo,
  removeManualRegion,
  undo,
  updateManualRegion,
  editEntity,
  setKept,
  setKeptMany,
  setEntityTypeMany,
  removeEntities,
  mergeEntitiesMany,
  addWantedPerson,
  removeWantedPerson,
  setEntityRole,
  setEntityColor,
  setPersonRedaction,
  search,
  suggest,
  type CaseView,
  type TabId,
  type EntityTypeInfo,
  type EntityId,
  type EntityType,
  type RedactionColor,
  type Mention,
  type MentionRef,
  type WordView,
  type NewEntityDetails,
  type Target,
  type PageInfo,
  type QueryKind,
  type SearchResult,
} from "./engine";

/** Các mức zoom (điểm ảnh màn hình trên một điểm PDF, 1 = 100%); ngoài ra có "vừa khung". */
const ZOOM_STEPS = [0.25, 0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4];
/**
 * Độ phân giải dựng ảnh trang để hiển thị nét ở mức zoom `scale` trên màn hình
 * này: đủ điểm ảnh thiết bị cho mỗi điểm PDF, làm tròn lên theo bậc 72 dpi (để
 * không dựng lại sau mỗi lần cửa sổ đổi cỡ), trong khoảng 144–288 dpi. Bản đã
 * che luôn xuất ở độ phân giải gốc.
 */
function viewDpi(scale: number): number {
  const pxPerPt = Math.ceil(scale * window.devicePixelRatio - 0.05);
  return Math.min(Math.max(pxPerPt, 2), 4) * 72;
}

const EMPTY_CASE: CaseView = {
  entities: [],
  regions: [],
  kept_regions: [],
  manual_regions: [],
  wanted: [],
  documents: [],
  person_redaction: null,
  marking_ground_truth: false,
  can_clear: false,
  can_undo: false,
  can_redo: false,
};

interface Props {
  doc: TabId;
  /** Tài liệu của tab trong Hồ sơ dùng chung: để đổi trang Hồ sơ sang trang Tài liệu. */
  engineDoc: number;
  path: string;
  pages: PageInfo[];
  /** Tab đang xem: chỉ tab này nhận phím tắt và giữ ảnh trang. */
  active: boolean;
  ocr: Ocr;
  /** Lúc Tài liệu bắt đầu OCR, để ước thời gian còn lại. */
  ocrStartedAt: number;
  types: EntityTypeInfo[];
  /** Hồ sơ vừa đổi: có thay đổi chưa xuất. Không đổi giữa các lần vẽ (để không tải lại Hồ sơ), như `onSaved`. */
  onChanged(doc: TabId): void;
  /** Vừa lưu Dữ liệu chuẩn. */
  onSaved(doc: TabId): void;
  /** Hồ sơ đổi từ tab khác (thêm/gỡ Tài liệu, Hoàn tác chung): tải lại màn Duyệt. */
  refreshKey: number;
  /** Nhảy tới từ tab khác (bấm Lần nhắc ở Tài liệu khác): tới trang và chọn Lần nhắc. */
  pendingJump: { casePage: number; mention: MentionRef | null } | null;
  onJumpDone(): void;
  /** Nhảy sang Tài liệu khác của Hồ sơ (bấm Lần nhắc ở đó). */
  onGoToDoc(engineDoc: number, casePage: number, mention: MentionRef | null): void;
  /** Hoàn tác / Làm lại đổi tab khác: giao diện chuyển sang tab đó. */
  onReviewChanged(tabs: TabId[]): void;
  /** Đang xuất (tab nào cũng được): chỉ xuất một Tài liệu một lúc. */
  exporting: boolean;
  /** Tiến độ xuất Tài liệu này. */
  exportProgress: { done: number; total: number } | null;
  /** Mẫu xuất đang chọn trong Cài đặt, cho chú thích nút Xuất. */
  exportLabel: string;
  /** Hỏi chỗ lưu rồi xuất Bản đã che của Tài liệu `doc`; trả về thông báo (`null` khi huỷ). */
  onExport(doc: TabId): Promise<string | null>;
}

/**
 * Mỗi tab chỉ vẽ lại khi dữ liệu của chính nó đổi, không phải mỗi lần tab khác
 * báo tiến độ OCR. Các hàm truyền vào phải ổn định giữa các lần vẽ.
 */
export const DocumentView = memo(DocumentViewImpl, (a, b) =>
  (Object.keys(b) as (keyof Props)[]).every((k) => (k === "ocr" ? sameOcr(a.ocr, b.ocr) : a[k] === b[k])),
);

/** Trạng thái OCR giống hệt (App dựng lại đối tượng mới mỗi lần vẽ). */
function sameOcr(a: Ocr, b: Ocr): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

function DocumentViewImpl(p: Props) {
  const { doc, pages } = p;
  const [page, setPage] = useState(0);
  const [zoom, setZoom] = useState<number | "fit">("fit");
  /** Bề ngang khung xem trang, để zoom "vừa khung". */
  const [areaWidth, setAreaWidth] = useState(0);
  const areaRef = useRef<HTMLElement>(null);
  /** Công cụ "Vẽ Vùng che" (như giữ Shift); tắt: bôi đen chữ. */
  const [drawMode, setDrawMode] = useState(false);
  const [sideTab, setSideTab] = useState<"entities" | "person" | "review" | "search">("entities");
  /** Tiền tố id riêng của tab này (nhiều tab cùng mở). */
  const sideId = `doc-${doc}-side`;
  const [imageUrl, setImageUrl] = useState<string | null>(null);
  /** Ảnh trang đã dựng, theo độ phân giải hiện tại (đổi zoom thì thay bộ mới). */
  const images = useRef<PageImages | null>(null);
  /** Trang của ảnh đang hiện: đổi độ phân giải thì giữ ảnh cũ tới khi có ảnh mới. */
  const shownPage = useRef<number | null>(null);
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
  const [searchRequest, setSearchRequest] = useState<SearchRequest | null>(null);
  const [status, setStatus] = useState(`${pages.length} trang`);
  const [caseState, setCaseState] = useState<CaseView>(EMPTY_CASE);
  const [results, setResults] = useState<SearchResult[]>([]);
  /** Popup Đề xuất che đang mở. */
  const [choosingSuggest, setChoosingSuggest] = useState(false);
  const [suggesting, setSuggesting] = useState(false);
  const { onChanged } = p;
  /** Trang đầu của Tài liệu này, tính theo Hồ sơ dùng chung (Tài liệu đầu là 0). */
  const pageStart = caseState.documents.find((d) => d.id === p.engineDoc)?.start ?? 0;
  /** Trang Hồ sơ có thuộc Tài liệu đang xem không. */
  const inDoc = (casePage: number) => casePage >= pageStart && casePage < pageStart + pages.length;
  /** Đang hỏi câu thứ mấy trong thẻ Chưa chắc (`null`: chưa mở thẻ). */
  const [askIndex, setAskIndex] = useState<number | null>(null);
  /** Vùng che vẽ tay chưa gắn Thực thể. */
  const regions = caseState.manual_regions;
  const selectedRegion = regions.find((r) => r.id === selectedId) ?? null;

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

  // OCR xong, sang tab này, hay Hồ sơ đổi từ tab khác: lấy Hồ sơ mới nhất.
  // Tab ẩn không tải (đỡ tốn): mở lại tab thì tải.
  useEffect(() => {
    if (!p.active || p.ocr.state !== "done") return;
    let cancelled = false;
    void caseView(doc).then((v) => !cancelled && setCase(v, false));
    return () => {
      cancelled = true;
    };
  }, [p.active, p.ocr.state, p.refreshKey, doc, setCase]);

  const info = pages[page];
  // Vừa khung: `areaWidth` đã trừ lề của khung xem (kích thước phần nội dung).
  const fitScale = info && areaWidth > 0 ? Math.max(ZOOM_STEPS[0], (areaWidth - 2) / info.width_pt) : 1;
  /** Điểm ảnh màn hình trên một điểm PDF. */
  const scale = zoom === "fit" ? fitScale : zoom;
  const renderDpi = viewDpi(scale);

  useEffect(() => {
    // Tab ẩn: bỏ ảnh trang khỏi bộ nhớ, dựng lại khi quay về.
    if (!p.active) {
      images.current?.clear();
      images.current = null;
      shownPage.current = null;
      return setImageUrl(null);
    }
    if (images.current?.dpi !== renderDpi) {
      images.current?.clear();
      images.current = new PageImages(doc, renderDpi);
    }
    const cache = images.current;
    const neighbours = [page + 1, page - 1].filter((n) => n >= 0 && n < pages.length);
    const ready = cache.peek(page);
    if (ready) {
      setImageUrl(ready);
      shownPage.current = page;
      cache.prefetch(neighbours);
      return;
    }
    // Sang trang khác: bỏ ảnh cũ; chỉ đổi độ phân giải: giữ ảnh cũ tới khi có ảnh mới.
    if (shownPage.current !== page) setImageUrl(null);
    let cancelled = false;
    cache
      .get(page)
      .then((u) => {
        if (cancelled) return;
        setImageUrl(u);
        shownPage.current = page;
        cache.prefetch(neighbours);
      })
      .catch((e) => setStatus(`Lỗi hiển thị trang: ${e}`));
    return () => {
      cancelled = true;
    };
  }, [p.active, pages, page, renderDpi, doc]);

  // Lật trang thì đóng menu bôi đen (đoạn chữ đã chọn thuộc trang cũ).
  useEffect(() => setMenu(null), [page]);

  // "Tìm mọi chỗ giống thế này" trong menu bôi đen: mở thẻ Tìm để che.
  useEffect(() => {
    if (searchRequest) setSideTab("search");
  }, [searchRequest]);

  /** Các chỗ Chưa chắc của Tài liệu đang xem, theo thứ tự trên trang. */
  const needsReview = useMemo(
    () => needsReviewItems(caseState).filter((i) => inDoc(i.mention.page)),
    [caseState, pageStart, pages.length],
  );
  const needsReviewKeys = useMemo(() => new Set(needsReview.map((i) => mentionKey(i.at))), [needsReview]);
  /** Số Người trong cả Hồ sơ (huy hiệu nút toolbar và thẻ Người). */
  const personCount = caseState.entities.filter((e) => e.entity_type === "Person").length;
  /** Câu đang hỏi trong thẻ Chưa chắc (kẹp trong danh sách, vì trả lời ở màn
   * chi tiết cũng làm danh sách ngắn lại); chỉ nhảy trang khi đang ở thẻ đó. */
  const reviewIndex =
    sideTab === "review" ? Math.min(askIndex ?? 0, Math.max(needsReview.length - 1, 0)) : null;
  const askItem = reviewIndex === null ? null : (needsReview[reviewIndex] ?? null);

  // Đang hỏi lần lượt: trang nhảy tới chỗ của câu đang hỏi và chọn nó (cả sau
  // mỗi lần trả lời, vì Hồ sơ đổi thì bỏ chọn).
  useEffect(() => {
    if (!askItem) return;
    setPage(askItem.mention.page - pageStart);
    setSelectedMention(askItem.at);
    // Chỉ khi sang câu khác hay Hồ sơ đổi, không phải mỗi lần vẽ.
  }, [askItem && mentionKey(askItem.at), caseState]);

  // Nhảy tới từ tab khác: tới đúng trang và chọn Lần nhắc (nếu có).
  useEffect(() => {
    if (!p.pendingJump || caseState.documents.length === 0) return;
    setPage(p.pendingJump.casePage - pageStart);
    setSelectedMention(p.pendingJump.mention);
    // Đang xem thẻ Người mà chỗ nhảy tới cũng là Người thì ở lại.
    const jumpType = p.pendingJump.mention
      ? caseState.entities.find((e) => e.id === p.pendingJump!.mention!.entity)?.entity_type
      : null;
    if (!(sideTab === "person" && jumpType === "Person")) setSideTab("entities");
    p.onJumpDone();
  }, [p.pendingJump, caseState, pageStart, sideTab]);

  /** Thẻ đã mở Chưa chắc (để "Về danh sách" quay lại đúng chỗ). */
  const [reviewFrom, setReviewFrom] = useState<"entities" | "person">("entities");
  /** Mở thẻ Chưa chắc ở câu `index` (duyệt trong cột phải, trang nhảy theo). */
  function openReview(index: number) {
    setReviewFrom(sideTab === "person" ? "person" : "entities");
    setFocused(null);
    setAskIndex(index);
    setSideTab("review");
  }
  /** Rời thẻ Chưa chắc, về lại thẻ đã mở nó. */
  function closeReview() {
    setAskIndex(null);
    setSideTab(reviewFrom);
  }

  /**
   * Chọn (hoặc bỏ chọn) một Lần nhắc trên trang. Chỗ Chưa chắc thì cột hỏi "là
   * ai?" cho chỗ đó; chỗ khác thì cột mở màn chi tiết Thực thể của nó.
   */
  function pickOnPage(at: MentionRef | null) {
    setSelectedMention(at);
    if (!at) return;
    const k = needsReview.findIndex((i) => i.at.entity === at.entity && i.at.index === at.index);
    if (k >= 0) return openReview(k);
    setAskIndex(null);
    revealEntity(at.entity);
  }

  /** Mở màn chi tiết mà không đá khỏi thẻ Người khi nó hiện được Thực thể đó. */
  function revealEntity(id: EntityId) {
    setFocused(id);
    if (sideTab === "person" && caseState.entities.find((e) => e.id === id)?.entity_type !== "Person") {
      setSideTab("entities");
    }
  }

  /** Gán vai trò cho Người (một bước Hoàn tác). */
  async function setRole(id: EntityId, role: string | null) {
    try {
      const before = caseState.entities.find((e) => e.id === id)?.role ?? null;
      setCase(await setEntityRole(doc, id, role));
      if (role && role !== before) setStatus(`Vai trò: ${role} (${MOD_KEY}Z để Hoàn tác)`);
      else if (!role && before) setStatus(`Đã xoá vai trò (${before}) (${MOD_KEY}Z để Hoàn tác)`);
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
    }
  }

  /** Đặt màu che cho Thực thể (một bước Hoàn tác). */
  async function setColor(id: EntityId, color: RedactionColor) {
    try {
      const before = caseState.entities.find((e) => e.id === id)?.color ?? null;
      setCase(await setEntityColor(doc, id, color));
      if (before !== color) setStatus(`Màu che: ${redactionColor(color).name} (${MOD_KEY}Z để Hoàn tác)`);
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
    }
  }

  /** Chạy một thao tác hàng loạt và báo trạng thái; trả `false` khi lỗi để giữ lựa chọn. */
  async function applyBulk(run: () => Promise<CaseView>, message: string): Promise<boolean> {
    try {
      setCase(await run());
      setStatus(message);
      return true;
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
      return false;
    }
  }

  /** Các thao tác hàng loạt trên Thực thể đã chọn (mỗi thao tác một bước Hoàn tác). */
  function keepMany(ids: EntityId[], kept: boolean): Promise<boolean> {
    return applyBulk(
      () => setKeptMany(doc, ids, kept),
      `${kept ? "Đã giữ lại" : "Đã che lại"} ${ids.length} Thực thể (${MOD_KEY}Z để Hoàn tác)`,
    );
  }

  function typeMany(ids: EntityId[], type: EntityType): Promise<boolean> {
    // Chọn đúng Nhãn che đang có thì không gọi engine (tránh báo "Hoàn tác" cho bước rỗng).
    if (!ids.some((id) => caseState.entities.find((e) => e.id === id)?.entity_type !== type)) return Promise.resolve(true);
    const name = p.types.find((t) => t.id === type)?.name ?? type;
    return applyBulk(
      () => setEntityTypeMany(doc, ids, type),
      `Đã đổi Nhãn che ${ids.length} Thực thể thành ${name} (${MOD_KEY}Z để Hoàn tác)`,
    );
  }

  function removeMany(ids: EntityId[]): Promise<boolean> {
    return applyBulk(() => removeEntities(doc, ids), `Đã xoá ${ids.length} Thực thể (${MOD_KEY}Z để Hoàn tác)`);
  }

  async function mergeMany(ids: EntityId[], into: EntityId): Promise<boolean> {
    const target = caseState.entities.find((e) => e.id === into);
    const sources = ids.filter((id) => id !== into).length;
    const ok = await applyBulk(
      () => mergeEntitiesMany(doc, ids, into),
      `Đã gộp ${sources} Thực thể vào “${target?.value ?? ""}” (${MOD_KEY}Z để Hoàn tác)`,
    );
    if (ok) setFocused(into);
    return ok;
  }

  /** Ghi tên một Người để chờ (dùng được khi Hồ sơ chưa có Tài liệu nào). */
  async function addWanted(name: string, role: string | null) {
    try {
      setCase(await addWantedPerson(doc, name, role));
      setStatus(`Đã ghi chờ "${name}"${role ? ` (${role})` : ""}: thêm Tài liệu nhắc tới thì tự che (${MOD_KEY}Z để Hoàn tác)`);
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
    }
  }

  /** Bỏ một người chờ. */
  async function removeWanted(name: string) {
    try {
      setCase(await removeWantedPerson(doc, name));
      setStatus(`Đã bỏ chờ "${name}" (${MOD_KEY}Z để Hoàn tác)`);
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
    }
  }

  /** Trả lời "là ai?" cho chỗ Chưa chắc `at` (một bước Hoàn tác). */
  async function choose(at: MentionRef, choice: Choice) {
    const owner = caseState.entities.find((e) => e.id === at.entity);
    const m = owner?.mentions[at.index];
    const answer =
      choice === "remove"
        ? "không che"
        : choice === "new"
          ? "Thực thể mới"
          : (caseState.entities.find((e) => e.id === choice.owner)?.value ?? "");
    const change =
      choice === "remove"
        ? removeMention(doc, at)
        : choice === "new"
          ? splitEntity(doc, at.entity, [at.index])
          : moveMention(doc, at, choice.owner);
    try {
      setCase(await change);
      if (m) setStatus(`“${m.text}” ở trang ${m.page - pageStart + 1}: ${answer} (${MOD_KEY}Z để Hoàn tác)`);
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
    }
  }

  // Theo dõi bề ngang khung xem để zoom "vừa khung".
  useEffect(() => {
    const area = areaRef.current;
    if (!area) return;
    const observer = new ResizeObserver(([e]) => setAreaWidth(e.contentRect.width));
    observer.observe(area);
    return () => observer.disconnect();
  }, []);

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
  const onUndo = useCallback(async () => {
    if (!caseState.can_undo) return;
    try {
      const r = await undo(doc);
      setCase(r.view);
      p.onReviewChanged(r.changed_tabs);
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
    }
  }, [caseState.can_undo, doc, p]);
  const onRedo = useCallback(async () => {
    if (!caseState.can_redo) return;
    try {
      const r = await redo(doc);
      setCase(r.view);
      p.onReviewChanged(r.changed_tabs);
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
    }
  }, [caseState.can_redo, doc, p]);

  useEffect(() => {
    if (!p.active) return;
    const onKey = (e: KeyboardEvent) => {
      // Menu, hộp thoại hay menu bôi đen đang mở: phím (kể cả Esc) là của chúng.
      if (document.querySelector(".menu, .dialog, .popover")) return;
      // Trong ô gõ chữ, Cmd/Ctrl+Z là Hoàn tác chữ vừa gõ của ô đó.
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "z" && !typingIn(e.target)) {
        e.preventDefault();
        if (e.shiftKey) onRedo();
        else onUndo();
        return;
      }
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
      // Phím mũi tên trong thanh tab, nhóm thẻ, nhóm chọn, mép kéo cột: không lật trang.
      if (e.target instanceof Element && e.target.closest('.doc-tabs, [role="tablist"], [role="radiogroup"], [role="separator"]'))
        return;
      if (e.key === "Escape") setDrawMode(false);
      if ((e.key === "Delete" || e.key === "Backspace") && selectedId) deleteSelected();
      if (e.key === "PageDown" || e.key === "ArrowRight") goToPage(1);
      if (e.key === "PageUp" || e.key === "ArrowLeft") goToPage(-1);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [p.active, selectedId, deleteSelected, goToPage, onUndo, onRedo]);

  async function onExport() {
    setStatus("");
    if (needsReview.length > 0) {
      const go = await ask(
        `Còn ${needsReview.length} chỗ chưa chắc là của ai trong Tài liệu này. Các chỗ này vẫn được che, nhưng có thể sai Tên nhãn.`,
        { title: "Còn chỗ chưa chắc", kind: "warning", okLabel: "Vẫn xuất", cancelLabel: "Duyệt trước" },
      );
      if (!go) return openReview(0);
    }
    const message = await p.onExport(doc);
    if (message) setStatus(message);
  }

  /** Xoá hết chỗ che sau khi hỏi lại: về như lúc vừa OCR xong, quên các chỗ đã xoá. */
  async function onClear() {
    const counts = [
      caseState.entities.length > 0 && `${caseState.entities.length} Thực thể`,
      regions.length > 0 && `${regions.length} Vùng che`,
      caseState.wanted.length > 0 && `${caseState.wanted.length} người chờ`,
    ].filter(Boolean);
    const docs = caseState.documents.length;
    // Trang trống, chỉ còn nhớ các chỗ đã xoá: hỏi về việc quên chúng.
    const [question, okLabel] =
      counts.length > 0
        ? [
            `Xoá hết ${counts.join(" và ")} trong Hồ sơ này (${docs} Tài liệu) để làm lại? Có thể Hoàn tác.`,
            "Xoá hết",
          ]
        : [
            `Quên các chỗ đã xoá trong Hồ sơ này (${docs} Tài liệu) để Đề xuất che che lại đủ? Có thể Hoàn tác.`,
            "Quên",
          ];
    const go = await ask(question, { title: "Xoá hết chỗ che", kind: "warning", okLabel, cancelLabel: "Huỷ" });
    if (!go) return;
    try {
      setCase(await clear(doc));
      setStatus(`Đã xoá hết chỗ che (${MOD_KEY}Z để Hoàn tác)`);
    } catch (e) {
      setStatus(`Lỗi: ${e}`);
    }
  }

  /** Đề xuất che các Nhãn che `types` (và con dấu) đã chọn trong popup; Thực thể đã có giữ nguyên. */
  async function onSuggest(types: EntityType[], seals: boolean) {
    setChoosingSuggest(false);
    const before = caseState.entities.length;
    const sealsBefore = caseState.manual_regions.filter((r) => r.seal).length;
    setSuggesting(true);
    try {
      const view = await suggest(doc, types, seals);
      setCase(view);
      const added = [
        ...(types.length > 0 ? [`${view.entities.length - before} Thực thể`] : []),
        ...(seals ? [`${view.manual_regions.filter((r) => r.seal).length - sealsBefore} con dấu`] : []),
      ];
      setStatus(`Đề xuất che đã thêm ${added.join(", ")}, hãy soát lại`);
    } catch (e) {
      setStatus(`Đề xuất che thất bại: ${e}`);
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

  /** Đoạn chữ bôi đen trên trang `onPage` (chỉ số trong Tài liệu) thành Lần nhắc
   * (engine dựng lại chữ và Vùng che; trang tính theo Hồ sơ). */
  function selectionMention(sel: TextSelection, onPage: number): Mention {
    return {
      text: sel.text,
      spans: sel.spans.map((s) => ({ page: onPage + pageStart, word: s.word, chars: { start: s.start, end: s.end } })),
      regions: [],
    };
  }

  /** Bấm (không kéo) trên lớp chữ: chọn Vùng che vẽ tay hoặc Lần nhắc tại đó. */
  function clickAt(pt: { x: number; y: number }) {
    const inside = (r: { x: number; y: number; width: number; height: number }) =>
      pt.x >= r.x && pt.x <= r.x + r.width && pt.y >= r.y && pt.y <= r.y + r.height;
    const manual = onPage.find(inside);
    const mention = caseState.regions.find((r) => r.region.page === page + pageStart && r.mention && inside(r.region));
    setSelectedId(manual?.id ?? null);
    pickOnPage(manual ? null : (mention?.mention ?? null));
  }

  async function attachSelected(target: Target, details?: NewEntityDetails) {
    if (!selectedId) return;
    setCase(await attachManualRegion(doc, selectedId, target, details));
  }

  /** Gắn hay bỏ Nhãn che Con dấu, chữ ký cho Vùng che vẽ tay đang chọn. */
  function setSelectedSeal(seal: boolean) {
    if (selectedRegion) void apply(updateManualRegion(doc, { ...selectedRegion, seal }));
  }

  /** Khung danh sách Thực thể dùng chung: thẻ Thực thể hiện toàn bộ, thẻ Người
   * lọc sẵn theo Nhãn Tên người (mặc định chip "Cả Hồ sơ", khớp huy hiệu đếm). */
  function entityPanel(typeFilter: EntityType | null, defaultChip?: Chip) {
    return (
      <EntityPanel
        entityTypes={p.types}
        entities={caseState.entities}
        manualRegions={regions}
        caseReady={ocrDone}
        docStart={pageStart}
        docEnd={pageStart + pages.length}
        documents={caseState.documents}
        currentDoc={p.engineDoc}
        personRedaction={caseState.person_redaction}
        onPersonRedaction={(style) => void apply(setPersonRedaction(doc, style))}
        typeFilter={typeFilter}
        defaultChip={defaultChip}
        showRole={typeFilter === "Person"}
        onRole={setRole}
        onColor={setColor}
        onKeepMany={keepMany}
        onTypeMany={typeMany}
        onRemoveMany={removeMany}
        onMergeMany={mergeMany}
        open={focused}
        onOpen={openEntity}
        selectedMention={selectedMention}
        selectedRegion={selectedId}
        onSelectRegion={(r) => {
          setPage(r.page - pageStart);
          setSelectedMention(null);
          setSelectedId(r.id);
        }}
        onGoToMention={(at, n) => {
          if (inDoc(n)) {
            setPage(n - pageStart);
            setSelectedMention(at);
            return;
          }
          const target = caseState.documents.find((d) => n >= d.start && n < d.end);
          if (target) p.onGoToDoc(target.id, n, at);
        }}
        onSearchText={(text, ignoreDiacritics) => setSearchRequest({ text, nonce: Date.now(), ignoreDiacritics })}
        onRemove={(id) => void apply(removeEntity(doc, id))}
        onKeep={(id, kept) => void apply(setKept(doc, id, kept))}
        onEdit={async (id, edit) => setCase(await editEntity(doc, id, edit))}
        onMerge={async (from, into) => {
          setCase(await mergeEntities(doc, from, into));
          setFocused(into);
        }}
        onSplit={async (id, indices) => setCase(await splitEntity(doc, id, indices))}
        onRemoveMention={async (at) => setCase(await removeMention(doc, at))}
        onChoose={(at, c) => void choose(at, c)}
      />
    );
  }

  /** Mở màn chi tiết một Thực thể; trang đang xem không có Lần nhắc nào của nó thì sang trang đầu tiên có trong Tài liệu này. */
  function openEntity(id: EntityId | null) {
    setFocused(id);
    const e = caseState.entities.find((x) => x.id === id);
    if (e && !e.mentions.some((m) => m.page === page + pageStart)) {
      const first = e.mentions.find((m) => inDoc(m.page));
      if (first) setPage(first.page - pageStart);
    }
  }

  const zoomBy = (direction: 1 | -1) =>
    setZoom(
      direction > 0
        ? (ZOOM_STEPS.find((z) => z > scale + 0.01) ?? ZOOM_STEPS[ZOOM_STEPS.length - 1])
        : ([...ZOOM_STEPS].reverse().find((z) => z < scale - 0.01) ?? ZOOM_STEPS[0]),
    );
  const onPage = regions.filter((r) => r.page === page + pageStart);
  const ocrDone = p.ocr.state === "done";
  const ocrPending = p.ocr.state === "running" || p.ocr.state === "queued";
  /** OCR đã kết thúc (thành công hay thất bại): Đề xuất che dùng được. */
  const ocrEnded = ocrFinished(p.ocr);
  const marking = caseState.marking_ground_truth;
  /** Lớp chữ bôi đen được chỉ có khi OCR xong; trước đó (hay khi OCR thất bại) chỉ vẽ Vùng che được. */
  const textReady = ocrDone;
  const drawing = drawMode || shiftHeld || !textReady;
  const activeEntities = caseState.entities.filter((e) => !e.kept).length;

  return (
    <div style={{ display: p.active ? "flex" : "none", flexDirection: "column", flex: 1, minHeight: 0 }}>
      <div className="toolbar" role="toolbar" aria-label="Thao tác trên Tài liệu">
        <div className="toolbar-group">
          <button className="btn btn-ghost btn-icon" onClick={onUndo} disabled={!caseState.can_undo} title="Hoàn tác (⌘Z / Ctrl+Z)" aria-label="Hoàn tác">
            <Undo2 size={18} />
          </button>
          <button className="btn btn-ghost btn-icon" onClick={onRedo} disabled={!caseState.can_redo} title="Làm lại (⇧⌘Z / Ctrl+Shift+Z)" aria-label="Làm lại">
            <Redo2 size={18} />
          </button>
        </div>
        <div className="toolbar-sep" />
        <div className="toolbar-group" role="group" aria-label="Công cụ trên trang">
          <button
            className="btn btn-ghost"
            aria-pressed={!drawing}
            onClick={() => setDrawMode(false)}
            disabled={!textReady}
            title={
              textReady
                ? "Bôi chữ: bôi đen chữ trên trang để che"
                : p.ocr.state === "failed"
                  ? "OCR thất bại: chỉ vẽ Vùng che bằng tay được"
                  : "Chờ OCR xong để bôi đen chữ (trong lúc chờ vẫn vẽ Vùng che được)"
            }
            aria-label="Bôi chữ"
          >
            <TextCursor size={16} />
            <span className="btn-label">Bôi chữ</span>
          </button>
          <button
            className="btn btn-ghost"
            aria-pressed={drawing}
            onClick={() => setDrawMode(true)}
            title="Vẽ Vùng che: kéo để vẽ bằng tay (hoặc giữ Shift khi kéo). Esc: quay lại bôi chữ"
            aria-label="Vẽ Vùng che"
          >
            <SquareDashed size={16} />
            <span className="btn-label">Vẽ Vùng che</span>
          </button>
        </div>
        <div className="toolbar-sep" />
        <button
          className="btn btn-ghost"
          onClick={() => setChoosingSuggest(true)}
          disabled={!ocrEnded || suggesting || marking}
          aria-label="Đề xuất che"
          title={
            !ocrEnded
              ? "Chờ OCR xong"
              : marking
                ? MARKING_HINT
                : "Chọn Nhãn che để tự nhận diện và che; Thực thể đã có và chỗ đã bỏ giữ nguyên"
          }
        >
          {suggesting ? <LoaderCircle size={16} className="spin" /> : <Sparkles size={16} />}
          <span className="btn-label">{suggesting ? "Đang đề xuất…" : "Đề xuất che"}</span>
        </button>
        <button
          className="btn btn-ghost"
          onClick={() => {
            setFocused(null);
            setSideTab("person");
          }}
          aria-label="Người trong Hồ sơ"
          title="Xem mọi Người trong Hồ sơ"
        >
          <Users size={16} />
          <span className="btn-label">Người</span>
          {personCount > 0 && <span className="badge">{personCount}</span>}
        </button>
        {marking && (
          <span className="badge badge-accent" title={MARKING_HINT}>
            Dữ liệu chuẩn
          </span>
        )}

        <div className="toolbar-spacer" />
        <div className="toolbar-group" aria-label="Trang">
          <button className="btn btn-ghost btn-icon" onClick={() => goToPage(-1)} disabled={page === 0} title="Trang trước (←, PageUp)" aria-label="Trang trước">
            <ChevronLeft size={18} />
          </button>
          <span className="page-indicator">
            Trang {page + 1} / {pages.length}
          </span>
          <button
            className="btn btn-ghost btn-icon"
            onClick={() => goToPage(1)}
            disabled={page >= pages.length - 1}
            title="Trang sau (→, PageDown)"
            aria-label="Trang sau"
          >
            <ChevronRight size={18} />
          </button>
        </div>
        <div className="toolbar-sep" />
        <div className="toolbar-group" aria-label="Zoom">
          <button className="btn btn-ghost btn-icon" onClick={() => zoomBy(-1)} disabled={scale <= ZOOM_STEPS[0]} title="Thu nhỏ" aria-label="Thu nhỏ">
            <ZoomOut size={18} />
          </button>
          <button
            className="btn btn-ghost btn-sm zoom-label"
            onClick={() => setZoom("fit")}
            title="Vừa bề ngang khung"
            aria-pressed={zoom === "fit"}
          >
            {zoom === "fit" ? "Vừa khung" : `${Math.round(scale * 100)}%`}
          </button>
          <button
            className="btn btn-ghost btn-icon"
            onClick={() => zoomBy(1)}
            disabled={scale >= ZOOM_STEPS[ZOOM_STEPS.length - 1]}
            title="Phóng to"
            aria-label="Phóng to"
          >
            <ZoomIn size={18} />
          </button>
        </div>
        <div className="toolbar-spacer" />

        <Menu trigger={<Ellipsis size={18} />} label="Thêm thao tác">
          {(close) => (
            <>
              <ReferenceTableMenuItems
                doc={doc}
                documentPath={p.path}
                caseReady={ocrDone}
                close={close}
                onMessage={setStatus}
              />
              <div className="menu-separator" role="separator" />
              <GroundTruthMenuItems
                doc={doc}
                documentPath={p.path}
                caseReady={ocrDone}
                marking={marking}
                entities={caseState.entities.length}
                documents={caseState.documents.length}
                unattached={regions.length}
                close={close}
                onSaved={() => p.onSaved(doc)}
                onOpened={(v) => {
                  // Vừa mở từ file: không phải thay đổi chưa lưu.
                  setCase(v, false);
                  setRecent([]);
                }}
                // Bật, tắt chế độ không đổi Bản đã che: không phải thay đổi chưa xuất.
                onMarkingChanged={(v) => setCase(v, false)}
                onMessage={setStatus}
              />
              <div className="menu-separator" role="separator" />
              <button
                className="menu-item menu-item-danger"
                role="menuitem"
                onClick={() => {
                  close();
                  void onClear();
                }}
                disabled={!caseState.can_clear || suggesting}
                title={
                  suggesting
                    ? "Chờ Đề xuất che xong"
                    : "Bỏ mọi Thực thể, Vùng che và quên các chỗ đã xoá, để che lại từ đầu (Hoàn tác được)"
                }
              >
                <Eraser size={16} />
                Xoá hết chỗ che…
              </button>
            </>
          )}
        </Menu>
        <button
          className="btn btn-primary"
          onClick={() => void onExport()}
          disabled={ocrPending || p.exporting}
          title={ocrPending ? "Chờ OCR xong" : `Xuất Bản đã che của Tài liệu này. Mẫu xuất: ${p.exportLabel} (đổi trong Cài đặt)`}
        >
          {p.exportProgress ? <LoaderCircle size={16} className="spin" /> : <FileDown size={16} />}
          {p.exportProgress ? `Đang xuất ${p.exportProgress.done}/${p.exportProgress.total}` : "Xuất Bản đã che"}
        </button>
      </div>
      {needsReview.length > 0 && <NeedsReviewRibbon count={needsReview.length} onStart={() => openReview(0)} />}
      <OcrBanner ocr={p.ocr} pages={pages.length} startedAt={p.ocrStartedAt} />
      {choosingSuggest && (
        <SuggestDialog
          entityTypes={p.types}
          ocrFailed={p.ocr.state === "failed"}
          onStart={(types, seals) => void onSuggest(types, seals)}
          onClose={() => setChoosingSuggest(false)}
        />
      )}
      <div className="workspace">
        <main className="canvas-area" ref={areaRef} style={{ cursor: drawing ? "crosshair" : undefined }}>
          {info && (
            <div className="page-sheet">
              <PageCanvas
                page={page + pageStart}
                info={info}
                imageUrl={imageUrl}
                scale={scale}
                regions={onPage}
                entityRegions={caseState.regions.filter((r) => r.region.page === page + pageStart)}
                hitRegions={results.flatMap((r) => r.mention.regions.filter((g) => g.page === page + pageStart))}
                keptRegions={caseState.kept_regions.filter((r) => r.region.page === page + pageStart)}
                selectedId={selectedId}
                onSelect={setSelectedId}
                selectedMention={selectedMention}
                onSelectMention={pickOnPage}
                needsReview={needsReviewKeys}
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
                  passThrough={drawing}
                  onSelect={(selection, at) => setMenu({ selection, at, page })}
                  onClick={clickAt}
                />
              )}
            </div>
          )}
        </main>
        <aside className="sidebar" aria-label="Duyệt">
          <SidebarResizer />
          <SelectionPanel
            entityTypes={p.types}
            entities={caseState.entities}
            region={selectedRegion}
            caseReady={ocrDone}
            onAttach={attachSelected}
            onDeleteRegion={deleteSelected}
            onSealChange={setSelectedSeal}
          />
          <div className="sidebar-tabs">
            <div className="segmented sidebar-tablist" role="tablist" aria-label="Cột Duyệt">
              <button
                role="tab"
                id={`${sideId}-entities-tab`}
                aria-controls={`${sideId}-entities`}
                aria-selected={sideTab === "entities"}
                onClick={() => setSideTab("entities")}
              >
                <Tags size={16} />
                <span className="sidebar-tab-label">Thực thể</span>
                {caseState.entities.length > 0 && (
                  <span className="badge sidebar-tab-count" title={`${caseState.entities.length} Thực thể`}>
                    {caseState.entities.length}
                  </span>
                )}
              </button>
              <button
                role="tab"
                id={`${sideId}-person-tab`}
                aria-controls={`${sideId}-person`}
                aria-selected={sideTab === "person"}
                onClick={() => setSideTab("person")}
              >
                <Users size={16} />
                <span className="sidebar-tab-label">Người</span>
                {personCount > 0 && (
                  <span className="badge sidebar-tab-count" title={`${personCount} người trong Hồ sơ`}>
                    {personCount}
                  </span>
                )}
              </button>
              <button
                role="tab"
                id={`${sideId}-review-tab`}
                aria-controls={`${sideId}-review`}
                aria-selected={sideTab === "review"}
                onClick={() => openReview(askIndex ?? 0)}
                className={needsReview.length > 0 ? "seg-review" : undefined}
              >
                <TriangleAlert size={16} />
                <span className="sidebar-tab-label">Chưa chắc</span>
                {needsReview.length > 0 && (
                  <span
                    className="badge badge-uncertain sidebar-tab-count"
                    title={`${needsReview.length} chỗ chưa chắc là của ai`}
                  >
                    {needsReview.length}
                  </span>
                )}
              </button>
              <button
                role="tab"
                id={`${sideId}-search-tab`}
                aria-controls={`${sideId}-search`}
                aria-selected={sideTab === "search"}
                onClick={() => setSideTab("search")}
              >
                <Search size={16} />
                <span className="sidebar-tab-label">Tìm để che</span>
              </button>
            </div>
          </div>
          <div
            className="sidebar-panel"
            role="tabpanel"
            id={`${sideId}-entities`}
            aria-labelledby={`${sideId}-entities-tab`}
            hidden={sideTab !== "entities"}
          >
            {entityPanel(null)}
          </div>
          <div
            className="sidebar-panel"
            role="tabpanel"
            id={`${sideId}-person`}
            aria-labelledby={`${sideId}-person-tab`}
            hidden={sideTab !== "person"}
          >
            <WantedList
              wanted={caseState.wanted}
              onAdd={(name, role) => void addWanted(name, role)}
              onRemove={(name) => void removeWanted(name)}
            />
            {entityPanel("Person", "all")}
          </div>
          <div
            className="sidebar-panel"
            role="tabpanel"
            id={`${sideId}-review`}
            aria-labelledby={`${sideId}-review-tab`}
            hidden={sideTab !== "review"}
          >
            <NeedsReviewWizard
              items={needsReview}
              index={reviewIndex ?? 0}
              entities={caseState.entities}
              active={p.active && sideTab === "review"}
              onChoose={(at, c) => void choose(at, c)}
              onSkip={() => setAskIndex((reviewIndex ?? 0) + 1)}
              onRestart={() => setAskIndex(0)}
              onExit={closeReview}
              docStart={pageStart}
            />
          </div>
          <div
            className="sidebar-body"
            role="tabpanel"
            id={`${sideId}-search`}
            aria-labelledby={`${sideId}-search-tab`}
            hidden={sideTab !== "search"}
          >
            <SearchPanel
              caseReady={ocrDone}
              entityTypes={p.types}
              entities={caseState.entities}
              onSearch={(query, options) => search(doc, query, options)}
              onApply={addAndRemember}
              request={searchRequest}
              onResults={setResults}
              onGoTo={(n) => {
                if (inDoc(n)) {
                  setPage(n - pageStart);
                  return;
                }
                const target = caseState.documents.find((d) => n >= d.start && n < d.end);
                if (target) p.onGoToDoc(target.id, n, null);
              }}
            />
          </div>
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
      <footer className="statusbar">
        <span className="statusbar-message" title={status}>
          {status}
        </span>
        {p.exportProgress && (
          <span style={{ display: "flex", gap: 6, alignItems: "center" }}>
            Đang xuất trang {p.exportProgress.done}/{p.exportProgress.total}
            <progress value={p.exportProgress.done} max={Math.max(p.exportProgress.total, 1)} />
          </span>
        )}
        {ocrDone && <span>{activeEntities} Thực thể bị che</span>}
        {regions.length > 0 && <span>{regions.length} Vùng che vẽ tay chưa gắn</span>}
        {needsReview.length > 0 && (
          <button className="statusbar-warn" onClick={() => openReview(0)} title="Duyệt các chỗ chưa chắc">
            <TriangleAlert size={12} />
            {needsReview.length} chỗ chưa chắc
          </button>
        )}
        <span className="statusbar-hints">
          Bôi đen chữ để che · <span className="kbd">{SHIFT_KEY}</span> kéo để vẽ · <span className="kbd">{MOD_KEY}Z</span>{" "}
          hoàn tác
        </span>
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

/** Mép trái của cột phải: kéo (hoặc ← → khi đang chọn) để đổi bề rộng cột của mọi tab. */
function SidebarResizer() {
  /** Bề rộng hiện tại của cột chứa mép kéo (cột của tab đang xem). */
  const width = (handle: HTMLElement) => handle.parentElement?.offsetWidth ?? SIDEBAR_MIN;
  return (
    <div
      className="sidebar-resizer"
      role="separator"
      aria-orientation="vertical"
      aria-label="Đổi bề rộng cột"
      tabIndex={0}
      title="Kéo để đổi bề rộng cột"
      onPointerDown={(e) => {
        e.preventDefault();
        const handle = e.currentTarget;
        handle.setPointerCapture(e.pointerId);
        const startX = e.clientX;
        const startWidth = width(handle);
        const move = (ev: PointerEvent) => setSidebarWidth(startWidth + startX - ev.clientX, false);
        const up = (ev: PointerEvent) => {
          setSidebarWidth(startWidth + startX - ev.clientX, true);
          handle.removeEventListener("pointermove", move);
          handle.removeEventListener("pointerup", up);
        };
        handle.addEventListener("pointermove", move);
        handle.addEventListener("pointerup", up);
      }}
      onKeyDown={(e) => {
        if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
        e.preventDefault();
        setSidebarWidth(width(e.currentTarget) + (e.key === "ArrowLeft" ? 16 : -16), true);
      }}
    />
  );
}
