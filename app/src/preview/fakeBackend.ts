// Backend giả cho trang xem thử giao diện (chỉ dùng khi dev, không đóng gói):
// trả lời các lệnh Tauri bằng một Tài liệu bịa ra, để chụp và soát giao diện
// mà không cần engine hay dữ liệu thật. Mọi tên, địa chỉ đều là giả.
import { emit } from "@tauri-apps/api/event";
import type {
  CaseView,
  EntityType,
  EntityTypeInfo,
  EntityView,
  LabeledRegion,
  ManualRegion,
  PageInfo,
  PersonRedaction,
  Rect,
  RedactionColor,
  WordView,
} from "../engine";
import { DEFAULT_PERSON_REDACTION } from "../personRedaction";
import { baseName, nameStem } from "../paths";
import { TABLE_FORMATS } from "../referenceTable";

const PAGE: PageInfo = { width_pt: 595, height_pt: 842, native_dpi: 300 };
const FONT_PT = 11;
const LINE_PT = 18;

const PAGE_LINES: string[][] = [
  [
    "TÒA ÁN NHÂN DÂN                                   CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM",
    "KHU VỰC 3 - TỈNH AN BÌNH                                Độc lập - Tự do - Hạnh phúc",
    "Bản án số: 12/2025/HS-ST",
    "",
    "BẢN ÁN HÌNH SỰ SƠ THẨM",
    "",
    "Thành phần Hội đồng xét xử sơ thẩm gồm có: Thẩm phán - Chủ tọa phiên tòa: Bà Nguyễn Thị Lan.",
    "Ngày 05 tháng 3 năm 2025, tại trụ sở Tòa án nhân dân khu vực 3 - tỉnh An Bình xét xử",
    "sơ thẩm công khai vụ án hình sự thụ lý số 40/2025/TLST-HS đối với bị cáo:",
    "Trần Văn Bình, sinh năm 1990; nơi cư trú: thôn Phú Xuân, xã An Hòa, tỉnh An Bình;",
    "nghề nghiệp: lao động tự do; trình độ văn hóa: 9/12; con ông Trần Văn Cường và",
    "bà Lê Thị Hoa. Bị hại: ông Phạm Quốc Dũng, sinh năm 1985, trú tại thôn Đông,",
    "xã An Hòa, tỉnh An Bình. Bị cáo Bình bị bắt tạm giữ từ ngày 11/01/2025.",
    "",
    "NỘI DUNG VỤ ÁN",
    "Khoảng 21 giờ ngày 10/01/2025, Trần Văn Bình đi bộ đến nhà ông Phạm Quốc Dũng",
    "tại thôn Đông, thấy cửa không khóa nên lẻn vào lấy một điện thoại di động.",
    "Bình mang điện thoại đi bán được 2.000.000 đồng rồi tiêu xài cá nhân hết.",
  ],
  [
    "NHẬN ĐỊNH CỦA TÒA ÁN",
    "Lời khai của bị cáo Trần Văn Bình tại phiên tòa phù hợp với lời khai của bị hại",
    "ông Phạm Quốc Dũng và các tài liệu có trong hồ sơ. Bình có nhân thân tốt, thành",
    "khẩn khai báo, đã bồi thường cho bị hại. Mẹ bị cáo là bà Lê Thị Hoa có đơn xin",
    "giảm nhẹ hình phạt cho bị cáo.",
    "",
    "QUYẾT ĐỊNH",
    "Tuyên bố bị cáo Trần Văn Bình phạm tội Trộm cắp tài sản.",
    "",
    "Người làm chứng: anh Đỗ Minh Tuấn, sinh năm 1992, CCCD số 001092004567, trú tại",
    "số 15 ngõ 4 đường Lê Lợi, phường Bắc Sơn, tỉnh An Bình; chị Vũ Thị Mai, nhân viên",
    "Công ty TNHH Bình Minh. Tang vật: điện thoại di động số IMEI 356938035643809.",
    "Người liên quan: ông Lê Văn Bình, em họ bị cáo, trú tại thôn Đông.",
    "Anh Tuấn và chị Mai đều xác nhận bị cáo Bình có mặt tại nhà ông Phạm Quốc Dũng.",
  ],
];

/** Dòng hai cột (có khoảng trắng dài): mỗi cột một đoạn, cột phải bắt đầu ở giữa trang. */
function lineSegments(line: string): { text: string; x: number }[] {
  const parts = line.split(/ {3,}/);
  if (parts.length === 2) return [{ text: parts[0], x: 60 }, { text: parts[1], x: 320 }];
  const centred = /^[A-ZÀ-Ỹ\s]+$/.test(line) && line.length < 40;
  return [{ text: line, x: centred ? (PAGE.width_pt - measure(line)) / 2 : 60 }];
}

const measurer = document.createElement("canvas").getContext("2d")!;
function measure(text: string, size = FONT_PT): number {
  measurer.font = `${size}px "Times New Roman", serif`;
  return measurer.measureText(text).width;
}

/** Các từ của một trang, toạ độ điểm PDF. */
function words(page: number): WordView[] {
  const out: WordView[] = [];
  (PAGE_LINES[page] ?? []).forEach((line, i) => {
    const y = 80 + LINE_PT * i;
    for (const seg of lineSegments(line)) {
      let x = seg.x;
      for (const w of seg.text.split(" ").filter(Boolean)) {
        const width = measure(w);
        out.push({ index: out.length, text: w, bbox: { x, y, width, height: FONT_PT * 1.15 } });
        x += width + measure(" ");
      }
    }
  });
  return out;
}

/** Một chỗ có cụm chữ: khung, vị trí (trang, từ) và sáu từ ngữ cảnh mỗi bên. */
interface Found {
  page: number;
  word: number;
  rect: Rect;
  before: string;
  after: string;
}

/** Mọi chỗ có cụm `value` trên các trang (mỗi chỗ một khung). */
function phraseBoxes(value: string): Found[] {
  const needle = value.split(" ");
  const out: Found[] = [];
  PAGE_LINES.forEach((_, page) => {
    const ws = words(page);
    for (let i = 0; i + needle.length <= ws.length; i++) {
      const slice = ws.slice(i, i + needle.length);
      const clean = (s: string) => s.replace(/[.,;:]$/, "");
      if (slice.every((w, k) => clean(w.text) === needle[k])) {
        const x = slice[0].bbox.x;
        const right = Math.max(...slice.map((w) => w.bbox.x + w.bbox.width));
        const last = slice[slice.length - 1].text;
        const before = ws.slice(Math.max(0, i - 6), i).map((w) => w.text).join(" ");
        const after = [last.slice(clean(last).length), ...ws.slice(i + needle.length, i + needle.length + 6).map((w) => w.text)];
        out.push({
          page,
          word: i,
          rect: { x: x - 1, y: slice[0].bbox.y - 1, width: right - x + 2, height: slice[0].bbox.height + 2 },
          before: before ? `${before} ` : "",
          after: after.join(" "),
        });
      }
    }
  });
  return out;
}

export const ENTITY_TYPES: EntityTypeInfo[] = [
  { id: "Person", name: "Tên người" },
  { id: "Address", name: "Địa chỉ" },
  { id: "DocumentNumber", name: "Số văn bản" },
  { id: "IdNumber", name: "Giấy tờ" },
  { id: "Jurisdiction", name: "Khu vực" },
  { id: "Organization", name: "Tổ chức" },
  { id: "Other", name: "Khác" },
];

interface FakeEntity {
  id: number;
  type: EntityView["entity_type"];
  value: string;
  label: string | null;
  kept?: boolean;
  suggested?: boolean;
}

const ENTITIES: FakeEntity[] = [
  { id: 1, type: "Person", value: "Trần Văn Bình", label: "Người #1", suggested: true },
  { id: 3, type: "Person", value: "Lê Thị Hoa", label: "Người #2", suggested: true },
  { id: 4, type: "Person", value: "Phạm Quốc Dũng", label: "Người #3", suggested: true },
  { id: 5, type: "Person", value: "Trần Văn Cường", label: "Người #4" },
  { id: 6, type: "Person", value: "Nguyễn Thị Lan", label: null, kept: true, suggested: true },
  { id: 7, type: "Address", value: "thôn Phú Xuân", label: "Địa chỉ #1", suggested: true },
  { id: 8, type: "Address", value: "thôn Đông", label: "Địa chỉ #2", suggested: true },
  { id: 9, type: "Jurisdiction", value: "An Bình", label: "tỉnh A", suggested: true },
  { id: 10, type: "DocumentNumber", value: "12/2025/HS-ST", label: "Số văn bản #1", suggested: true },
  { id: 11, type: "Person", value: "Đỗ Minh Tuấn", label: "Người #5", suggested: true },
  { id: 12, type: "Person", value: "Vũ Thị Mai", label: "Người #6", suggested: true },
  { id: 13, type: "IdNumber", value: "001092004567", label: "Giấy tờ #1", suggested: true },
  { id: 14, type: "IdNumber", value: "356938035643809", label: "Giấy tờ #2" },
  { id: 15, type: "Address", value: "số 15 ngõ 4 đường Lê Lợi", label: "Địa chỉ #3", suggested: true },
  { id: 16, type: "Organization", value: "Công ty TNHH Bình Minh", label: "Công ty TNHH B", suggested: true },
  { id: 17, type: "Person", value: "Lê Văn Bình", label: "Người #7", suggested: true },
];

/** Tên gọi "Bình" đứng riêng: hai người cùng mang, nên mỗi chỗ là một chỗ Chưa chắc. */
const LONE = { word: "Bình", owners: [1, 17] };

/** Một Lần nhắc giả: chỗ trên trang, vị trí đọc, và khoá nếu là tên gọi đứng riêng. */
interface Placed extends Found {
  text: string;
  pos: number;
  lone: string | null;
}

/** Các Lần nhắc của từng Thực thể còn lại, theo thứ tự đọc. */
function layout(cs: CaseState, pageBase: number): Map<number, Placed[]> {
  const present = ENTITIES.filter((e) => !cs.removed.has(e.id));
  const out = new Map<number, Placed[]>();
  const taken = new Set<string>();
  for (const e of present) {
    const n = e.value.split(" ").length;
    const found = phraseBoxes(e.value).map((f) => ({
    ...f,
    page: f.page + pageBase,
    text: e.value,
    pos: (f.page + pageBase) * 1e6 + f.word,
    lone: null,
  }));
    found.forEach((f) => Array.from({ length: n }, (_, k) => taken.add(`${f.page}:${f.word + k}`)));
    out.set(e.id, found);
  }
  const owners = LONE.owners.filter((id) => out.has(id));
  for (const f of phraseBoxes(LONE.word)) {
    const page = f.page + pageBase;
    const key = `${page}:${f.word}`;
    if (taken.has(key) || cs.loneRemoved.has(key) || owners.length === 0) continue;
    const pos = page * 1e6 + f.word;
    // Tạm gán cho người được nhắc gần nhất phía trước, như Che đồng loạt.
    const before = owners
      .map((id) => ({ id, at: Math.max(-1, ...out.get(id)!.filter((m) => m.pos < pos).map((m) => m.pos)) }))
      .sort((a, b) => b.at - a.at)[0];
    const owner = cs.loneOwner.get(key) ?? before.id;
    out.get(owner)?.push({ ...f, page, text: LONE.word, pos, lone: key });
  }
  for (const list of out.values()) list.sort((a, b) => a.pos - b.pos);
  return out;
}

/** Trạng thái Duyệt dùng chung của một Hồ sơ giả (như `Review` dùng chung thật). */
interface CaseState {
  steps: number;
  redo: number;
  removed: Set<number>;
  kept: Set<number>;
  personRedaction: PersonRedaction;
  /** Đang đánh dấu Dữ liệu chuẩn. */
  marking: boolean;
  /** Vừa Xoá hết chỗ che: các Thực thể đã xoá không còn tính là chỗ đã xoá. */
  cleared: boolean;
  /** Tên gọi đứng riêng (khoá `trang:từ`): người dùng đã chọn là của ai, đã chọn xong, đã bỏ. */
  loneOwner: Map<string, number>;
  loneConfirmed: Set<string>;
  loneRemoved: Set<string>;
  /** Vai trò tố tụng của Người; Thực thể khác luôn `null`. */
  roles: Map<number, string>;
  /** Màu che đã chọn riêng; thiếu thì mặc định theo Nhãn che (Người vàng, còn lại đen). */
  colors: Map<number, RedactionColor>;
  /** Nhãn che đã đổi riêng (thao tác hàng loạt trong bản xem thử); thiếu: theo fixture. */
  types: Map<number, EntityType>;
  /** Tên nhãn đã đổi riêng khi đổi Nhãn che hàng loạt trong bản xem thử. */
  labels: Map<number, string>;
  /** Thực thể đã gộp vào Thực thể khác (`nguồn → đích`) trong bản xem thử. */
  merged: Map<number, number>;
  /** Người chờ Tài liệu nhắc tới (ghi tên trước, thêm Tài liệu sau). */
  wanted: { name: string; role: string | null }[];
  /** Lần xuất gần nhất từng Tài liệu: vân tay kế hoạch xuất lúc đó. */
  exports: Map<number, string>;
}

const defaultColor = (type: EntityType): RedactionColor => (type === "Person" ? "Yellow" : "Black");

/** Chữ đầu Tên nhãn tự động theo Nhãn che (bản xem thử đổi Nhãn che hàng loạt). */
const LABEL_PREFIX: Record<EntityType, string> = {
  Person: "Người",
  Address: "Địa chỉ",
  DocumentNumber: "Số văn bản",
  IdNumber: "Giấy tờ",
  Jurisdiction: "khu vực",
  Organization: "Tổ chức",
  Other: "Khác",
};

function freshState(personRedaction: PersonRedaction): CaseState {
  return {
    steps: 0,
    redo: 0,
    removed: new Set(),
    kept: new Set(),
    personRedaction,
    marking: false,
    cleared: false,
    loneOwner: new Map(),
    loneConfirmed: new Set(),
    loneRemoved: new Set(),
    roles: new Map(),
    colors: new Map(),
    types: new Map(),
    labels: new Map(),
    merged: new Map(),
    wanted: [],
    exports: new Map(),
  };
}

interface Doc {
  id: number;
  caseId: number;
  /** Mã Tài liệu ổn định trong Hồ sơ (không đánh lại khi gỡ Tài liệu khác). */
  engineDoc: number;
  /** Tên Tài liệu hiển thị. */
  name: string;
  /** Đường dẫn gốc lúc thêm (nhận trùng theo nội dung ~ cùng file). */
  path: string;
  /** Vùng che vẽ tay của riêng tab này (bản thật tính theo trang của Hồ sơ). */
  manual: ManualRegion[];
}

const docs = new Map<number, Doc>();
let nextDoc = 0;

/** Hồ sơ giả: tên, các Tài liệu theo thứ tự thêm, thư mục xuất lần trước. */
interface CaseDoc {
  name: string;
  path: string;
  engineDoc: number;
}
interface FakeCase {
  name: string;
  documents: CaseDoc[];
  exportDir: string | null;
  nextEngine: number;
  state: CaseState;
}
const cases = new Map<number, FakeCase>();
let nextCase = 0;

/** 8 trang mỗi Tài liệu giả (2 trang chữ + 6 trang trắng), như `open_document` cũ. */
const PAGES_PER_DOC = 8;
const PAGES: PageInfo[] = PAGE_LINES.map(() => PAGE).concat(Array(PAGES_PER_DOC - PAGE_LINES.length).fill(PAGE));


/** Các Tài liệu của Hồ sơ, theo thứ tự thêm vào (id ổn định, không đánh lại). */
function docsOfCase(caseId: number) {
  return [...docs.values()]
    .filter((d) => d.caseId === caseId)
    .map((d, i) => ({
      id: d.engineDoc,
      name: d.name,
      start: i * PAGES_PER_DOC,
      end: (i + 1) * PAGES_PER_DOC,
      has_text: ocrDone.has(d.id),
    }));
}

/** Trang Hồ sơ đầu tiên của tab = vị trí trong Hồ sơ × số trang mỗi Tài liệu. */
function pageBaseOf(d: Doc): number {
  return docsOfCase(d.caseId).findIndex((x) => x.name === d.name) * PAGES_PER_DOC;
}

/** Số chỗ Chưa chắc còn lại của tab (tính như kho thật: đếm từ trạng thái Duyệt). */
function needsReviewCount(d: Doc): number {
  const cs = cases.get(d.caseId)!.state;
  let n = 0;
  for (const list of layout(cs, pageBaseOf(d)).values())
    for (const m of list) if (m.lone && !cs.loneConfirmed.has(m.lone)) n++;
  return n;
}

/** Vân tay kế hoạch xuất của tab: đổi bất kỳ chỗ che, Tên nhãn hay lớp chữ nào cũng đổi. */
function fingerprint(d: Doc): string {
  const json = JSON.stringify({ ...view(d, true), documents: docsOfCase(d.caseId) });
  let h = 0x811c9dc5;
  for (let i = 0; i < json.length; i++) {
    h ^= json.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return (h >>> 0).toString(16);
}

/** Mở một tab giả trong Hồ sơ, xếp OCR như Tài liệu thật. */
function newTab(caseId: number, name: string, engineDoc: number, path: string, ocrDelayMs = 50): number {
  const id = ++nextDoc;
  docs.set(id, { id, caseId, engineDoc, name, path, manual: [] });
  scheduleOcr(id, ocrDelayMs);
  return id;
}

function view(doc: Doc, ocrDone: boolean): CaseView {
  const cs = cases.get(doc.caseId)!.state;
  const pageBase = pageBaseOf(doc);
  if (!ocrDone)
    return {
      entities: [],
      regions: [],
      kept_regions: [],
      manual_regions: doc.manual,
      documents: docsOfCase(doc.caseId),
      person_redaction: null,
      marking_ground_truth: false,
      wanted: cs.wanted,
      can_clear: doc.manual.length > 0,
      can_undo: cs.steps > 0,
      can_redo: cs.redo > 0,
    };
  const entities: EntityView[] = [];
  const regions: LabeledRegion[] = [];
  const kept_regions: LabeledRegion[] = [];
  const placed = layout(cs, pageBase);
  // Bản xem thử: Thực thể đã gộp vào đích thì Lần nhắc của nó tính cho đích.
  for (const [from, into] of cs.merged) {
    const source = placed.get(from);
    const target = placed.get(into);
    if (!source || !target) continue;
    placed.set(into, [...target, ...source].sort((a, b) => a.pos - b.pos));
    placed.delete(from);
  }
  const present = ENTITIES.filter((e) => placed.has(e.id)).map((e) => ({ e, found: placed.get(e.id)! }));
  const firsts = present.map(({ found }) => found[0]?.pos ?? Infinity).sort((a, b) => a - b);
  const loneOwners = LONE.owners.filter((id) => placed.has(id));
  for (const { e, found } of present) {
    const mentions = found.map((f) => {
      const unsure = f.lone !== null && !cs.loneConfirmed.has(f.lone);
      return {
        text: f.text,
        page: f.page,
        needs_review: unsure,
        before: f.before,
        after: f.after,
        possible_owners: unsure ? loneOwners : [],
      };
    });
    const kept = e.kept || cs.kept.has(e.id);
    const type = cs.types.get(e.id) ?? e.type;
    const color: RedactionColor = cs.colors.get(e.id) ?? defaultColor(type);
    const label = kept ? null : (cs.labels.get(e.id) ?? e.label);
    entities.push({
      id: e.id,
      entity_type: type,
      kept,
      suggested: !!e.suggested,
      label,
      category: null,
      custom_label: null,
      role: type === "Person" ? (cs.roles.get(e.id) ?? null) : null,
      color,
      value: e.value,
      mention_count: mentions.length,
      first_page: mentions[0]?.page ?? 0,
      appearance: firsts.indexOf(found[0]?.pos ?? Infinity),
      mentions,
      needs_review: mentions.filter((m) => m.needs_review).length,
    });
    found.forEach((f, index) =>
      (kept ? kept_regions : regions).push({
        region: { page: f.page, ...f.rect },
        label,
        mention: { entity: e.id, index },
        color,
      }),
    );
  }
  return {
    entities,
    regions,
    kept_regions,
    manual_regions: doc.manual,
    documents: docsOfCase(doc.caseId),
    person_redaction: cs.personRedaction,
    marking_ground_truth: cs.marking,
    wanted: cs.wanted,
    can_clear: entities.length > 0 || doc.manual.length > 0 || (cs.removed.size > 0 && !cs.cleared),
    can_undo: cs.steps > 0,
    can_redo: cs.redo > 0,
  };
}

/** Ảnh JPEG của một trang giả, dựng bằng canvas ở `dpi`. */
async function renderPage(page: number, dpi: number): Promise<ArrayBuffer> {
  const s = dpi / 72;
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(PAGE.width_pt * s);
  canvas.height = Math.round(PAGE.height_pt * s);
  const g = canvas.getContext("2d")!;
  g.fillStyle = "#fbfaf7";
  g.fillRect(0, 0, canvas.width, canvas.height);
  g.fillStyle = "#1c1c1c";
  g.textBaseline = "top";
  g.font = `${FONT_PT * s}px "Times New Roman", serif`;
  for (const w of words(page)) g.fillText(w.text, w.bbox.x * s, w.bbox.y * s);
  if (page === 0) {
    // Dấu đỏ của Tòa án ở góc, như bản scan thật.
    g.strokeStyle = "rgba(200,30,30,0.55)";
    g.lineWidth = 3 * s;
    g.beginPath();
    g.arc(120 * s, 760 * s, 38 * s, 0, Math.PI * 2);
    g.stroke();
  }
  const blob = await new Promise<Blob>((ok) => canvas.toBlob((b) => ok(b!), "image/jpeg", 0.85));
  return blob.arrayBuffer();
}

/** OCR giả: mỗi tab xong sau chốc lát, lần lượt như hàng đợi thật. */
const ocrDone = new Set<number>();
const ocrQueue: number[] = [];
let ocrRunning = false;
const OCR_TOTAL = PAGE_LINES.length * 4;
function scheduleOcr(doc: number, delayMs = 50) {
  setTimeout(() => {
    ocrQueue.push(doc);
    pumpOcr();
  }, delayMs);
}
function pumpOcr() {
  if (ocrRunning) return;
  const next = ocrQueue.shift();
  if (next === undefined) {
    void emit("ocr-queue", { running: null, waiting: [] });
    return;
  }
  ocrRunning = true;
  void emit("ocr-queue", { running: next, waiting: [...ocrQueue] });
  void emit("ocr-progress", { doc: next, done: 0, total: OCR_TOTAL });
  setTimeout(() => {
    ocrDone.add(next);
    void emit("ocr-progress", { doc: next, done: OCR_TOTAL, total: OCR_TOTAL });
    void emit("ocr-finished", { doc: next, error: null });
    ocrRunning = false;
    pumpOcr();
  }, 400);
}

{
  // Hồ sơ mẫu cho bản xem thử: một Hồ sơ một Tài liệu, và một Hồ sơ hai Tài
  // liệu dùng chung Thực thể (trang 8-15 lặp lại nội dung trang 0-7).
  const seed = (name: string, files: { name: string; path: string }[]): number => {
    const caseId = ++nextCase;
    cases.set(caseId, { name, documents: [], exportDir: null, nextEngine: 0, state: freshState(DEFAULT_PERSON_REDACTION) });
    const c = cases.get(caseId)!;
    for (const f of files) {
      const engineDoc = c.nextEngine++;
      c.documents.push({ name: f.name, path: f.path, engineDoc });
    }
    return caseId;
  };
  const demo1 = seed("Hồ sơ mẫu", [{ name: "cao-trang.pdf", path: "/Users/luatsu/Tai-lieu/cao-trang.pdf" }]);
  const demo2 = seed("Hồ sơ hai tài liệu", [
    { name: "cao-trang.pdf", path: "/Users/luatsu/Tai-lieu/cao-trang.pdf" },
    { name: "ban-an.pdf", path: "/Users/luatsu/Tai-lieu/ban-an.pdf" },
  ]);
  // Mở sẵn tab cho hai Hồ sơ mẫu (người xem chỉ việc bấm mở); OCR chạy trễ để
  // sự kiện xong tới sau khi giao diện đã đăng ký nghe.
  setTimeout(() => {
    for (const [caseId, f] of [[demo1, "cao-trang.pdf"], [demo2, "cao-trang.pdf"], [demo2, "ban-an.pdf"]] as const) {
      const c = cases.get(caseId)!;
      const stored = c.documents.find((x) => x.name === f)!;
      newTab(caseId, stored.name, stored.engineDoc, stored.path, 50);
    }
  }, 800);
}

export function handle(cmd: string, args: Record<string, unknown> = {}): unknown {
  const id = Number(args.doc);
  const doc = docs.get(id);
  const done = ocrDone.has(id);
  const withDocs = (d: Doc, v: CaseView): CaseView => ({ ...v, documents: docsOfCase(d.caseId) });
  const cs = doc ? cases.get(doc.caseId)!.state : null;
  const step = () => {
    if (cs) {
      cs.steps++;
      cs.redo = 0;
    }
    return withDocs(doc!, view(doc!, done));
  };
  switch (cmd) {
    case "entity_types":
      return ENTITY_TYPES;
    case "ocr_engines":
      return [
        { id: "Tesseract", name: "Tesseract", unavailable: null },
        { id: "AppleVision", name: "Apple Vision", unavailable: null },
      ];
    case "open_documents": {
      const paths = args.paths as string[];
      const caseId = ++nextCase;
      const first = nameStem(paths[0]);
      cases.set(caseId, {
        name: first,
        documents: [],
        exportDir: null,
        nextEngine: 0,
        state: freshState((args.personRedaction as PersonRedaction) ?? DEFAULT_PERSON_REDACTION),
      });
      const c = cases.get(caseId)!;
      const tabs = paths.map((p) => {
        const engineDoc = c.nextEngine++;
        c.documents.push({ name: baseName(p), path: p, engineDoc });
        const tab = newTab(caseId, baseName(p), engineDoc, p);
        return { doc: tab, engine_doc: engineDoc, name: baseName(p), pages: PAGES, needs_ocr: true, already_open: false };
      });
      return { case: caseId, name: first, tabs, already_open: false };
    }
    case "open_case": {
      const caseId = Number(args.id);
      const c = cases.get(caseId);
      if (!c) throw new Error("không có Hồ sơ");
      const open = [...docs.values()].filter((d) => d.caseId === caseId);
      const tabs = (open.length > 0 ? open : c.documents.map((f) => docs.get(newTab(caseId, f.name, f.engineDoc, f.path))!)).map(
        (d) => ({
          doc: d.id,
          engine_doc: d.engineDoc,
          name: d.name,
          pages: PAGES,
          needs_ocr: !ocrDone.has(d.id),
          already_open: open.length > 0,
        }),
      );
      for (const d of [...docs.values()].filter((dd) => dd.caseId === caseId && ocrDone.has(dd.id))) {
        const reemit = d.id;
        setTimeout(() => {
          void emit("ocr-progress", { doc: reemit, done: OCR_TOTAL, total: OCR_TOTAL });
          void emit("ocr-finished", { doc: reemit, error: null });
        }, 50);
      }
      return { case: caseId, name: c.name, tabs, already_open: open.length > 0 };
    }
    case "add_case_documents": {
      const caseId = Number(args.case);
      const c = cases.get(caseId);
      if (!c) throw new Error("không có Hồ sơ");
      const tabs = (args.paths as string[]).map((p) => {
        const known = [...docs.values()].find((d) => d.caseId === caseId && d.path === p);
        if (known) {
          return {
            doc: known.id,
            engine_doc: known.engineDoc,
            name: known.name,
            pages: PAGES,
            needs_ocr: false,
            already_open: true,
          };
        }
        const engineDoc = c.nextEngine++;
        c.documents.push({ name: baseName(p), path: p, engineDoc });
        const tab = newTab(caseId, baseName(p), engineDoc, p);
        return { doc: tab, engine_doc: engineDoc, name: baseName(p), pages: PAGES, needs_ocr: true, already_open: false };
      });
      return { case: caseId, name: c.name, tabs, already_open: false };
    }
    case "remove_case_document": {
      if (!doc) throw new Error("Tài liệu đã đóng");
      docs.delete(id);
      ocrDone.delete(id);
      const sibling = [...docs.values()].find((d) => d.caseId === doc.caseId);
      if (!sibling) return { ...view(doc, false), entities: [], regions: [], documents: [] };
      return withDocs(sibling, view(sibling, ocrDone.has(sibling.id)));
    }
    case "list_cases":
      return [...cases.entries()].map(([cid, c]) => {
        const open = [...docs.values()].filter((d) => d.caseId === cid);
        return {
          id: cid,
          name: c.name,
          document_count: c.documents.length,
          needs_review_count: open.reduce((n, d) => n + (ocrDone.has(d.id) ? needsReviewCount(d) : 0), 0),
          modified_at: new Date().toISOString(),
        };
      });
    case "create_case": {
      const caseId = ++nextCase;
      cases.set(caseId, {
        name: String(args.name),
        documents: [],
        exportDir: null,
        nextEngine: 0,
        state: freshState(DEFAULT_PERSON_REDACTION),
      });
      return caseId;
    }
    case "rename_case": {
      const c = cases.get(Number(args.id));
      if (c) c.name = String(args.name);
      return null;
    }
    case "delete_case": {
      const caseId = Number(args.id);
      for (const [tabId, d] of [...docs]) if (d.caseId === caseId) docs.delete(tabId);
      cases.delete(caseId);
      return null;
    }
    case "last_export_dir":
      return cases.get(Number(args.id))?.exportDir ?? null;
    case "case_export_status": {
      const caseId = Number(args.id);
      const open = [...docs.values()].filter((d) => d.caseId === caseId);
      const cs = cases.get(caseId)?.state;
      let exported = 0;
      let modified = 0;
      for (const d of open) {
        const at = cs?.exports.get(d.engineDoc);
        if (at === undefined) continue;
        exported++;
        if (at !== fingerprint(d)) modified++;
      }
      return { total: open.length, exported, modified };
    }
    case "export_status": {
      if (!doc) throw new Error("Tài liệu đã đóng");
      const cs = cases.get(doc.caseId)!.state;
      const at = cs.exports.get(doc.engineDoc);
      if (at === undefined) return { exported: false, modified_since_export: false };
      return { exported: true, modified_since_export: at !== fingerprint(doc) };
    }
    case "tab_uncertain_counts": {
      const anchor = docs.get(Number(args.doc));
      if (!anchor) return [];
      const order = docsOfCase(anchor.caseId);
      return order.map((d) => {
        const tab = [...docs.values()].find((x) => x.caseId === anchor.caseId && x.name === d.name);
        return { engine_doc: d.id, count: tab ? needsReviewCount(tab) : 0 };
      });
    }
    case "close_document":
      docs.delete(Number(args.doc));
      return null;
    case "render_page":
      return renderPage(Number(args.index) % PAGE_LINES.length, Number(args.dpi));
    case "page_words":
      return words(Number(args.page) % PAGE_LINES.length);
    case "case_view":
      return withDocs(doc!, view(doc!, done));
    case "suggest":
      // Sau Xoá hết chỗ che, Đề xuất che lại che các Thực thể đã xoá (đã quên chỗ đã xoá).
      if (cs!.cleared) {
        cs!.removed.clear();
        cs!.cleared = false;
        return step();
      }
      return withDocs(doc!, view(doc!, done));
    case "find_entities": {
      const q = String(args.query).toLowerCase();
      return view(doc!, done)
        .entities.filter((e) => e.value.toLowerCase().includes(q) || q.includes(e.value.toLowerCase()))
        .map((e) => ({ id: e.id, rank: 0 }));
    }
    case "search": {
      const q = String(args.query);
      const off = doc ? pageBaseOf(doc) : 0;
      return phraseBoxes(q).map((o) => ({
        mention: { text: q, spans: [], regions: [{ page: o.page + off, ...o.rect }] },
        taken_by: ENTITIES.find((e) => e.value === q)?.id ?? null,
      }));
    }
    case "add_manual_region":
      doc!.manual.push(args.region as ManualRegion);
      return step();
    case "update_manual_region": {
      const r = args.region as ManualRegion;
      doc!.manual = doc!.manual.map((m) => (m.id === r.id ? r : m));
      return step();
    }
    case "remove_manual_region":
    case "attach_manual_region":
      doc!.manual = doc!.manual.filter((m) => m.id !== args.id);
      return step();
    case "set_kept":
      if (args.kept) cs!.kept.add(Number(args.id));
      else cs!.kept.delete(Number(args.id));
      return step();
    case "set_kept_many": {
      const ids = (args.ids as number[] | undefined) ?? [];
      for (const id of ids) {
        if (args.kept) cs!.kept.add(Number(id));
        else cs!.kept.delete(Number(id));
      }
      return step();
    }
    case "remove_entities": {
      for (const id of (args.ids as number[] | undefined) ?? []) cs!.removed.add(Number(id));
      return step();
    }
    case "merge_entities_many": {
      const into = Number(args.into);
      for (const id of (args.ids as number[] | undefined) ?? []) {
        const from = Number(id);
        if (from === into) continue;
        // Nguồn đã gộp vào Thực thể khác thì chuyển tiếp sang đích mới.
        for (const [src, dst] of cs!.merged) if (dst === from) cs!.merged.set(src, into);
        cs!.merged.set(from, into);
        cs!.removed.delete(from);
      }
      return step();
    }
    case "set_entity_type_many": {
      const type = args.entityType as EntityType;
      const usedLabels = () =>
        new Set(ENTITIES.map((x) => cs!.labels.get(x.id) ?? x.label).filter((l): l is string => !!l));
      const nextLabel = () => {
        const used = usedLabels();
        if (type === "Jurisdiction") {
          for (let i = 1; ; i++) {
            const l = `khu vực ${String.fromCharCode(64 + i)}`;
            if (!used.has(l)) return l;
          }
        }
        const prefix = LABEL_PREFIX[type];
        for (let i = 1; ; i++) {
          const l = `${prefix} #${i}`;
          if (!used.has(l)) return l;
        }
      };
      for (const id of (args.ids as number[] | undefined) ?? []) {
        const n = Number(id);
        const e = ENTITIES.find((x) => x.id === n);
        const curType = cs!.types.get(n) ?? e?.type ?? type;
        cs!.types.set(n, type);
        if (type !== "Person") cs!.roles.delete(n);
        if (curType !== type && e?.label) cs!.labels.set(n, nextLabel());
      }
      return step();
    }
    case "set_entity_role": {
      const r = typeof args.role === "string" ? args.role.trim() : "";
      if (r) cs!.roles.set(Number(args.id), r);
      else cs!.roles.delete(Number(args.id));
      return step();
    }
    case "set_entity_color": {
      cs!.colors.set(Number(args.id), args.color as RedactionColor);
      return step();
    }
    case "add_wanted_person": {
      const name = typeof args.name === "string" ? args.name.trim() : "";
      if (!name) throw new Error("tên người chờ không được để trống");
      if (cs!.wanted.some((w) => w.name === name)) throw new Error(`đã có người chờ ${name}`);
      const role = typeof args.role === "string" && args.role.trim() ? args.role.trim() : null;
      cs!.wanted.push({ name, role });
      return step();
    }
    case "remove_wanted_person": {
      const before = cs!.wanted.length;
      cs!.wanted = cs!.wanted.filter((w) => w.name !== args.name);
      if (cs!.wanted.length === before) throw new Error(`không có người chờ ${args.name}`);
      return step();
    }
    case "case_wanted": {
      const c = cases.get(Number(args.case));
      if (!c) throw new Error("không có Hồ sơ");
      return c.state.wanted;
    }
    case "add_case_wanted":
    case "remove_case_wanted": {
      const c = cases.get(Number(args.case));
      if (!c) throw new Error("không có Hồ sơ");
      if (cmd === "add_case_wanted") {
        const name = typeof args.name === "string" ? args.name.trim() : "";
        if (!name) throw new Error("tên người chờ không được để trống");
        if (c.state.wanted.some((w) => w.name === name)) throw new Error(`đã có người chờ ${name}`);
        const role = typeof args.role === "string" && args.role.trim() ? args.role.trim() : null;
        c.state.wanted.push({ name, role });
      } else {
        const before = c.state.wanted.length;
        c.state.wanted = c.state.wanted.filter((w) => w.name !== args.name);
        if (c.state.wanted.length === before) throw new Error(`không có người chờ ${args.name}`);
      }
      return c.state.wanted;
    }
    case "remove_entity":
      cs!.removed.add(Number(args.id));
      return step();
    case "clear":
      for (const e of ENTITIES) cs!.removed.add(e.id);
      cs!.kept.clear();
      cs!.roles.clear();
      cs!.colors.clear();
      cs!.types.clear();
      cs!.labels.clear();
      cs!.merged.clear();
      doc!.manual = [];
      cs!.cleared = true;
      return step();
    case "set_person_redaction":
      cs!.personRedaction = args.style as PersonRedaction;
      return step();
    case "undo":
      if (cs!.steps > 0) {
        cs!.steps--;
        cs!.redo++;
      }
      return { view: withDocs(doc!, view(doc!, done)), changed_tabs: [id] };
    case "redo":
      if (cs!.redo > 0) {
        cs!.redo--;
        cs!.steps++;
      }
      return { view: withDocs(doc!, view(doc!, done)), changed_tabs: [id] };
    case "move_mention":
    case "split_entity":
    case "remove_mention": {
      // Chỉ tên gọi đứng riêng là đổi được trong bản xem thử.
      const at = (args.at as { entity: number; index: number } | undefined) ?? {
        entity: Number(args.id),
        index: (args.indices as number[])[0],
      };
      const key = layout(cs!, pageBaseOf(doc!)).get(at.entity)?.[at.index]?.lone;
      if (key && cmd === "remove_mention") cs!.loneRemoved.add(key);
      else if (key) {
        cs!.loneConfirmed.add(key);
        if (cmd === "move_mention") cs!.loneOwner.set(key, Number(args.to));
      }
      return step();
    }
    case "add_mentions":
    case "merge_entities":
    case "edit_entity":
      return step();
    case "open_ground_truth":
      cs!.marking = true;
      return step();
    case "set_marking_ground_truth":
      cs!.marking = Boolean(args.on);
      return withDocs(doc!, view(doc!, done));
    case "default_output_path":
      return "/Users/luatsu/Tai-lieu/ban-an_da-che.pdf";
    case "default_ground_truth_path":
      return "/Users/luatsu/Tai-lieu/ban-an.truth.json";
    case "export_target": {
      const format = TABLE_FORMATS.find((f) => f.id === args.tableFormat);
      const table = format ? { path: `${args.dir}/ban-an_doi-chieu.${format.extension}`, exists: false } : null;
      return { path: `${args.dir}/ban-an_da-che.pdf`, exists: false, table };
    }
    case "default_reference_table_path":
      return `/Users/luatsu/Tai-lieu/ban-an_doi-chieu.${TABLE_FORMATS.find((f) => f.id === args.format)?.extension}`;
    case "export_reference_table": {
      if (doc) {
        const out = String(args.output ?? "");
        const dir = out.split(/[\\/]/).slice(0, -1).join("/");
        if (dir) cases.get(doc.caseId)!.exportDir = dir;
      }
      return null;
    }
    case "save_ground_truth":
      return null;
    case "export_redacted": {
      if (doc) {
        const c = cases.get(doc.caseId)!;
        c.state.exports.set(doc.engineDoc, fingerprint(doc));
        const out = String(args.output ?? "");
        const dir = out.split(/[\\/]/).slice(0, -1).join("/");
        if (dir) c.exportDir = dir;
      }
      return new Promise((ok) => setTimeout(() => ok(null), 400));
    }
    case "pick_pdfs":
      return ["/Users/luatsu/Tai-lieu/BA-12-2025-HSST.pdf", "/Users/luatsu/Tai-lieu/CT-40-2025.pdf", "/Users/luatsu/Tai-lieu/BA-07-2025-DS.pdf"];
    case "plugin:dialog|open":
      return (args.options as { multiple?: boolean } | undefined)?.multiple
        ? ["/Users/luatsu/Tai-lieu/BA-12-2025-HSST.pdf", "/Users/luatsu/Tai-lieu/CT-40-2025.pdf", "/Users/luatsu/Tai-lieu/BA-07-2025-DS.pdf"]
        : "/Users/luatsu/Tai-lieu";
    case "plugin:dialog|save":
      return "/Users/luatsu/Tai-lieu/ban-an_da-che.pdf";
    case "plugin:dialog|ask":
    case "plugin:dialog|confirm":
      return true;
    case "plugin:dialog|message": {
      // `ask`, `confirm` (bản plugin mới) hỏi qua `message` rồi so kết quả với
      // nhãn nút đồng ý: trả về nhãn đó, như người dùng bấm đồng ý.
      const buttons = args.buttons as string | { OkCancelCustom?: [string, string]; OkCustom?: string } | undefined;
      if (buttons === "YesNo" || buttons === "YesNoCancel") return "Yes";
      if (typeof buttons === "object") return buttons.OkCancelCustom?.[0] ?? buttons.OkCustom ?? "Ok";
      return "Ok";
    }
    default:
      return null;
  }
}
