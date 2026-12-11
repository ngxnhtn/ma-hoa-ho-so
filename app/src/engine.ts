// Lời gọi sang engine qua Tauri. Toạ độ luôn tính bằng điểm PDF, gốc trên-trái.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface PageInfo {
  width_pt: number;
  height_pt: number;
  native_dpi: number;
}

/** Hình chữ nhật tính bằng điểm PDF, gốc trên-trái. */
export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface RedactionRegion extends Rect {
  /** Chỉ số trang, bắt đầu từ 0. */
  page: number;
}

/** Nhãn che của Thực thể, theo thứ tự hiện trong mọi danh sách. */
export type EntityType = "Person" | "Address" | "DocumentNumber" | "IdNumber" | "Jurisdiction" | "Organization" | "Other";

export type EntityId = number;

/** Nhãn che kèm tên hiện trong danh sách ("Tên người"). */
export interface EntityTypeInfo {
  id: EntityType;
  name: string;
}

/** Lần nhắc: giữ nguyên cấu trúc của engine để gửi lại khi gắn vào Thực thể. */
export interface Mention {
  text: string;
  spans: { page: number; word: number; chars: { start: number; end: number } }[];
  regions: RedactionRegion[];
}

export interface SearchOptions {
  ignore_diacritics: boolean;
  ocr_tolerant: boolean;
}

export interface SearchResult {
  mention: Mention;
  taken_by: EntityId | null;
}

export type Target = { Existing: EntityId } | { New: { entity_type: EntityType; value: string } };

export interface EntityView {
  id: EntityId;
  entity_type: EntityType;
  /** Giữ lại: không che, không chiếm số Tên nhãn. */
  kept: boolean;
  /** Sinh ra từ Đề xuất của nhận diện tự động. */
  suggested: boolean;
  /** `null` khi Giữ lại. */
  label: string | null;
  /** Nhãn che tự đặt (Nhãn che Khác). */
  category: string | null;
  /** Tên nhãn tuỳ chỉnh (khi có, `label` chính là nó). */
  custom_label: string | null;
  value: string;
  mention_count: number;
  first_page: number;
  /** Thứ tự xuất hiện đầu tiên trên cả Tài liệu (0 là sớm nhất), để xếp phẳng. */
  appearance: number;
  /** Theo thứ tự đọc; vị trí trong mảng là `MentionRef.index`. */
  mentions: MentionView[];
  /** Số Lần nhắc Chưa chắc. */
  needs_review: number;
}

export interface MentionView {
  text: string;
  page: number;
  /** Che đồng loạt không chắc Lần nhắc này thuộc Thực thể (ví dụ hai người trùng tên gọi). */
  needs_review: boolean;
  /** Chữ quanh Lần nhắc trên trang: `before` + `text` + `after` đọc liền. */
  before: string;
  after: string;
  /** Lần nhắc Chưa chắc: các Thực thể nó có thể thuộc về (kể cả Thực thể đang giữ nó). Chắc chắn: rỗng. */
  possible_owners: EntityId[];
}

/** Chỉ tới một Lần nhắc: Thực thể và vị trí trong danh sách Lần nhắc của nó. */
export interface MentionRef {
  entity: EntityId;
  index: number;
}

/** Vùng che kèm Tên nhãn và Lần nhắc sở hữu nó (`null` với Vùng che vẽ tay chưa gắn). */
export interface LabeledRegion {
  region: RedactionRegion;
  label: string | null;
  mention: MentionRef | null;
}

/**
 * Vùng che không gắn Thực thể: vẽ tay (`id` do giao diện đặt), hay Đề xuất đặt
 * lên một con dấu (`id` dạng `dau-<số>`). Kéo, đổi cỡ, xoá như nhau.
 */
export interface ManualRegion extends RedactionRegion {
  id: string;
  /** Mang Nhãn che Con dấu, chữ ký: Bản đã che in {@link SEAL_LABEL}. Không có: ô đen không chữ. */
  seal?: boolean;
}

/** Tên nhãn của Vùng che vẽ tay mang Nhãn che Con dấu, chữ ký (giống engine). */
export const SEAL_LABEL = "Con dấu, chữ ký";

/** Màn Duyệt của một Tài liệu. Khi OCR chưa xong hoặc thất bại thì chỉ có Vùng che vẽ tay. */
export interface CaseView {
  entities: EntityView[];
  regions: LabeledRegion[];
  /** Vị trí các Lần nhắc của Thực thể Giữ lại: chỉ đánh dấu, không che. */
  kept_regions: LabeledRegion[];
  manual_regions: ManualRegion[];
  /** `null` khi OCR chưa xong (chưa có Hồ sơ). */
  person_redaction: PersonRedaction | null;
  /** Đang đánh dấu Dữ liệu chuẩn: không Đề xuất, không Che đồng loạt. */
  marking_ground_truth: boolean;
  /** Còn gì để Xoá hết chỗ che (Thực thể, Vùng che, hay chỗ đã xoá). */
  can_clear: boolean;
  can_undo: boolean;
  can_redo: boolean;
}

/** Một Tài liệu đang mở (một tab); không dùng lại sau khi đóng tab. */
export type DocId = number;

export interface OpenedDocument {
  doc: DocId;
  pages: PageInfo[];
  /** Tài liệu đã có tab từ trước: `doc` là tab đó. */
  already_open: boolean;
}

/**
 * Mở Tài liệu trong một tab mới và xếp vào hàng đợi OCR (Tài liệu đã có tab
 * thì trả về tab đó). Không Đề xuất: người dùng bấm Đề xuất che khi OCR xong.
 */
export const openDocument = (path: string, ocrEngine: OcrChoice, personRedaction: PersonRedaction) =>
  invoke<OpenedDocument>("open_document", { path, ocrEngine, personRedaction });

/** Cách che Người của một Hồ sơ: Che cả họ tên ("Người #1") hoặc Che Tên gọi ("Phạm Văn B"). */
export type PersonRedaction = "FullName" | "GivenName";
export const setPersonRedaction = (doc: DocId, style: PersonRedaction) =>
  invoke<CaseView>("set_person_redaction", { doc, style });

/** Engine OCR chọn trong Cài đặt; Apple Vision chỉ có trên macOS. */
export type OcrChoice = "Tesseract" | "AppleVision";
export interface OcrEngineInfo {
  id: OcrChoice;
  name: string;
  /** Lý do không dùng được trên máy này; `null` khi dùng được. */
  unavailable: string | null;
}
/** Các engine OCR của máy này (trên Windows chỉ có Tesseract). */
export const ocrEngines = () => invoke<OcrEngineInfo[]>("ocr_engines");
/**
 * Hộp chọn Tài liệu PDF (chọn được nhiều); `null` khi huỷ. Trên macOS, hộp được
 * dựng sẵn lúc khởi động và dùng lại, nên hiện gần như tức thì.
 */
export const pickPdfs = () => invoke<string[] | null>("pick_pdfs");
/** Đóng tab: huỷ OCR của Tài liệu đó (đang chạy hoặc đang chờ). */
export const closeDocument = (doc: DocId) => invoke<void>("close_document", { doc });

export async function renderPage(doc: DocId, index: number, dpi: number): Promise<string> {
  const jpeg = await invoke<ArrayBuffer>("render_page", { doc, index, dpi });
  return URL.createObjectURL(new Blob([jpeg], { type: "image/jpeg" }));
}

export const entityTypes = () => invoke<EntityTypeInfo[]>("entity_types");
export const caseView = (doc: DocId) => invoke<CaseView>("case_view", { doc });
/**
 * Đề xuất che: thêm Đề xuất thuộc các Nhãn che `types` thành Thực thể rồi Che đồng
 * loạt, giữ nguyên Thực thể đã có. `seals`: đặt cả Vùng che Con dấu, chữ ký lên
 * các con dấu đỏ. OCR thất bại thì chỉ con dấu (`types` rỗng).
 */
export const suggest = (doc: DocId, types: EntityType[], seals: boolean) =>
  invoke<CaseView>("suggest", { doc, types, seals });

/** Một từ OCR trên trang. */
export interface WordView {
  index: number;
  text: string;
  bbox: Rect;
}

export const pageWords = (doc: DocId, page: number) => invoke<WordView[]>("page_words", { doc, page });
export const search = (doc: DocId, query: string, options: SearchOptions) =>
  invoke<SearchResult[]>("search", { doc, query, options });
/** Thực thể khớp chữ tìm; `rank` 0 là giống nhất, bằng nhau là giống ngang nhau. */
export interface EntityMatch {
  id: EntityId;
  rank: number;
}
/**
 * Chữ gõ để lọc ("Typed": khớp Tên nhãn, Giá trị gốc, cả đầu từ và chữ cái đầu) hay
 * chữ vừa bôi đen ("Selected": phải gần như trùng Giá trị gốc).
 */
export type QueryKind = "Typed" | "Selected";
/** Thực thể khớp gần đúng `query` (bỏ dấu, sai một ký tự…), giống nhất trước. */
export const findEntities = (doc: DocId, query: string, kind: QueryKind) =>
  invoke<EntityMatch[]>("find_entities", { doc, query, kind });
/** Chi tiết cho Thực thể mới: Nhãn che tự đặt (Khác), Tên nhãn tuỳ chỉnh. */
export interface NewEntityDetails {
  category?: string;
  custom_label?: string;
}

/** `declined`: kết quả tìm kiếm đã bỏ chọn, để Che đồng loạt không gắn vào đó. */
export const addMentions = (
  doc: DocId,
  target: Target,
  mentions: Mention[],
  details?: NewEntityDetails,
  declined?: Mention[],
) => invoke<CaseView>("add_mentions", { doc, target, mentions, details: details ?? null, declined: declined ?? null });
export const removeEntity = (doc: DocId, id: EntityId) => invoke<CaseView>("remove_entity", { doc, id });
export const setKept = (doc: DocId, id: EntityId, kept: boolean) => invoke<CaseView>("set_kept", { doc, id, kept });
/** Gắn Vùng che vẽ tay `id` vào Thực thể (Vùng che rời danh sách vẽ tay). */
export const attachManualRegion = (doc: DocId, id: string, target: Target, details?: NewEntityDetails) =>
  invoke<CaseView>("attach_manual_region", { doc, id, target, details: details ?? null });
export const addManualRegion = (doc: DocId, region: ManualRegion) =>
  invoke<CaseView>("add_manual_region", { doc, region });
/** Gọi một lần khi thả chuột: kéo hay đổi cỡ là một bước Hoàn tác. */
export const updateManualRegion = (doc: DocId, region: ManualRegion) =>
  invoke<CaseView>("update_manual_region", { doc, region });
export const removeManualRegion = (doc: DocId, id: string) => invoke<CaseView>("remove_manual_region", { doc, id });
/** Xoá hết chỗ che: về như lúc vừa OCR xong, quên các chỗ đã xoá (một bước Hoàn tác). */
export const clear = (doc: DocId) => invoke<CaseView>("clear", { doc });
/** Hoàn tác, Làm lại một thao tác Duyệt của Tài liệu; lịch sử riêng từng tab. */
export const undo = (doc: DocId) => invoke<CaseView>("undo", { doc });
export const redo = (doc: DocId) => invoke<CaseView>("redo", { doc });
export const removeMention = (doc: DocId, at: MentionRef) => invoke<CaseView>("remove_mention", { doc, at });
export const mergeEntities = (doc: DocId, from: EntityId, into: EntityId) =>
  invoke<CaseView>("merge_entities", { doc, from, into });
export const splitEntity = (doc: DocId, id: EntityId, indices: number[]) =>
  invoke<CaseView>("split_entity", { doc, id, indices });
/** Sửa Thực thể: Nhãn che, Nhãn che tự đặt (chỉ Khác), Tên nhãn tuỳ chỉnh (`null`: Tên nhãn tự động). */
export interface EntityEdit {
  entityType: EntityType;
  category: string | null;
  customLabel: string | null;
}
/** Tên nhãn trùng thì báo lỗi và không đổi gì. */
export const editEntity = (doc: DocId, id: EntityId, edit: EntityEdit) =>
  invoke<CaseView>("edit_entity", { doc, id, ...edit });
/** Chọn Lần nhắc `at` là của Thực thể `to` (có thể chính Thực thể đang giữ nó): hết Chưa chắc. */
export const moveMention = (doc: DocId, at: MentionRef, to: EntityId) =>
  invoke<CaseView>("move_mention", { doc, at, to });

export const defaultGroundTruthPath = (input: string) => invoke<string>("default_ground_truth_path", { input });
export const saveGroundTruth = (doc: DocId, output: string) => invoke<void>("save_ground_truth", { doc, output });
/** Mở Dữ liệu chuẩn để sửa: thay mọi Thực thể, bật chế độ đánh dấu Dữ liệu chuẩn. */
export const openGroundTruth = (doc: DocId, input: string) => invoke<CaseView>("open_ground_truth", { doc, input });
/**
 * Bật, tắt chế độ đánh dấu Dữ liệu chuẩn (không phải một bước Hoàn tác). Chỉ bật
 * được khi Hồ sơ chưa có Thực thể nào.
 */
export const setMarkingGroundTruth = (doc: DocId, on: boolean) =>
  invoke<CaseView>("set_marking_ground_truth", { doc, on });

export const defaultOutputPath = (input: string) => invoke<string>("default_output_path", { input });

/** Kiểu màu của ảnh trang trong Bản đã che. */
export type ColorMode = "Color" | "Gray" | "BlackWhite";

/** Cách ghi ảnh trang của Bản đã che (như `ExportOptions` của engine). */
export interface ExportOptions {
  color: ColorMode;
  /** Độ phân giải tối đa (dpi); `null`: độ phân giải gốc. Không bao giờ phóng to quá ảnh scan. */
  max_dpi: number | null;
  /** Chất lượng JPEG (1–100) của ảnh Màu và Xám. */
  jpeg_quality: number;
}

/** Xuất Bản đã che: Vùng che vẽ tay cộng các Thực thể của Tài liệu, ảnh trang theo `options`. */
export const exportRedacted = (doc: DocId, output: string, options: ExportOptions) =>
  invoke<void>("export_redacted", { doc, output, options });

/** Một file sẽ ghi khi "Xuất tất cả"; `exists`: đã có file trùng tên. */
export interface TargetFile {
  path: string;
  exists: boolean;
}

/**
 * Bản đã che của `input` khi "Xuất tất cả" vào thư mục `dir`, cùng Bảng đối chiếu
 * định dạng `tableFormat` (khi Cài đặt bật xuất kèm).
 */
export const exportTarget = (dir: string, input: string, tableFormat: TableFormat | null) =>
  invoke<TargetFile & { table: TargetFile | null }>("export_target", { dir, input, tableFormat });

/** Định dạng file của Bảng đối chiếu. */
export type TableFormat = "Xlsx" | "Csv" | "Txt";

/** Bảng đối chiếu mặc định: `<tên gốc>_doi-chieu.<đuôi>` cạnh Tài liệu. */
export const defaultReferenceTablePath = (input: string, format: TableFormat) =>
  invoke<string>("default_reference_table_path", { input, format });

/** Xuất Bảng đối chiếu của Tài liệu `doc` (chứa Giá trị gốc); định dạng theo đuôi file. */
export const exportReferenceTable = (doc: DocId, output: string) =>
  invoke<void>("export_reference_table", { doc, output });

export interface ExportProgress {
  doc: DocId;
  done: number;
  total: number;
}

export async function onExportProgress(progress: (p: ExportProgress) => void): Promise<UnlistenFn> {
  return listen<ExportProgress>("export-progress", (e) => progress(e.payload));
}

export interface OcrProgress {
  doc: DocId;
  done: number;
  total: number;
}

export interface OcrFinished {
  doc: DocId;
  error: string | null;
}

/** Hàng đợi OCR: Tài liệu đang chạy và các Tài liệu đang chờ, theo thứ tự. */
export interface OcrQueue {
  running: DocId | null;
  waiting: DocId[];
}

export async function onOcrEvents(
  progress: (p: OcrProgress) => void,
  finished: (f: OcrFinished) => void,
  queue: (q: OcrQueue) => void,
): Promise<UnlistenFn> {
  const a = await listen<OcrProgress>("ocr-progress", (e) => progress(e.payload));
  const b = await listen<OcrFinished>("ocr-finished", (e) => finished(e.payload));
  const c = await listen<OcrQueue>("ocr-queue", (e) => queue(e.payload));
  return () => {
    a();
    b();
    c();
  };
}
