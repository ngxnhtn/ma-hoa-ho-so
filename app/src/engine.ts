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

/** 5 preset màu che (xem `redactionColors.ts`). */
export type RedactionColor = "Black" | "Yellow" | "Blue" | "Vermilion" | "Green";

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
  /** Vai trò tố tụng của Người; `null` khi chưa gán (Thực thể khác luôn `null`). */
  role: string | null;
  /** Màu che đã áp dụng (đã tính mặc định: Người vàng, còn lại đen). */
  color: RedactionColor;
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
  /** Màu tô ô (vùng vẽ tay không gắn Thực thể: đen). */
  color: RedactionColor;
}

/**
 * Vùng che không gắn Thực thể: vẽ tay (`id` do giao diện đặt), hay Đề xuất đặt
 * lên một con dấu (`id` dạng `dau-<số>`). Kéo, đổi cỡ, xoá như nhau.
 */
export interface ManualRegion extends RedactionRegion {
  id: string;
  /** Mang Nhãn che Con dấu, chữ ký: Bản đã che tẩy mực đỏ trong vùng thành màu giấy (chữ đen bên dưới vẫn đọc được), không in Tên nhãn. Không có: ô đen không chữ. */
  seal?: boolean;
}

/** Tên nhãn của Vùng che vẽ tay mang Nhãn che Con dấu, chữ ký (giống engine). */
export const SEAL_LABEL = "Con dấu, chữ ký";

/** Một Tài liệu của Hồ sơ trong màn Duyệt (`start`: trang đầu, `end`: sau trang cuối, tính theo Hồ sơ). */
export interface CaseDocumentInfo {
  id: number;
  name: string;
  start: number;
  end: number;
  has_text: boolean;
}

/** Màn Duyệt của một Tài liệu. Khi OCR chưa xong hoặc thất bại thì chỉ có Vùng che vẽ tay. Thực thể, Vùng che và trang tính trên cả Hồ sơ; giao diện lọc theo Tài liệu đang xem (`documents`). */
export interface CaseView {
  entities: EntityView[];
  regions: LabeledRegion[];
  /** Vị trí các Lần nhắc của Thực thể Giữ lại: chỉ đánh dấu, không che. */
  kept_regions: LabeledRegion[];
  manual_regions: ManualRegion[];
  /** Người chờ Tài liệu nhắc tới (ghi tên trước, thêm Tài liệu sau). */
  wanted: WantedPersonView[];
  /** Các Tài liệu của Hồ sơ, theo thứ tự thêm vào. */
  documents: CaseDocumentInfo[];
  /** `null` khi OCR chưa xong (chưa có Hồ sơ). */
  person_redaction: PersonRedaction | null;
  /** Đang đánh dấu Dữ liệu chuẩn: không Đề xuất, không Che đồng loạt. */
  marking_ground_truth: boolean;
  /** Còn gì để Xoá hết chỗ che (Thực thể, Vùng che, hay chỗ đã xoá). */
  can_clear: boolean;
  can_undo: boolean;
  can_redo: boolean;
}

/** Kết quả Hoàn tác / Làm lại: màn Duyệt mới và các tab có Bản đã che đổi theo. */
export interface ReviewChanged {
  view: CaseView;
  changed_tabs: TabId[];
}

/** Một tab đang mở (một Tài liệu của một Hồ sơ); không dùng lại sau khi đóng tab. */
export type TabId = number;

/** Chỉ tới một Hồ sơ đã lưu trong kho. */
export type StoredCaseId = number;

/** Một Hồ sơ trong danh sách màn đầu. */
export interface CaseSummary {
  id: StoredCaseId;
  name: string;
  document_count: number;
  needs_review_count: number;
  /** Lần sửa gần nhất (ngày giờ UTC, ISO 8601). */
  modified_at: string;
}

/** Một tab vừa mở (hay đã có) của Hồ sơ. */
export interface OpenedTab {
  doc: TabId;
  /** Tài liệu của tab trong Hồ sơ dùng chung. */
  engine_doc: number;
  /** Tên Tài liệu hiển thị (tên file, không kèm đường dẫn). */
  name: string;
  pages: PageInfo[];
  /** Tài liệu chưa OCR xong: đã xếp vào hàng đợi, xong báo qua `ocr-finished`. */
  needs_ocr: boolean;
  already_open: boolean;
}

/** Các tab vừa mở của một Hồ sơ. */
export interface OpenedCase {
  case: StoredCaseId;
  name: string;
  tabs: OpenedTab[];
  /** Hồ sơ đã có tab từ trước: không mở thêm. */
  already_open: boolean;
}

/**
 * Mở các PDF thành một Hồ sơ mới (tên lấy theo file đầu tiên): mỗi Tài liệu
 * một tab, dùng chung Thực thể, OCR lần lượt. Mọi PDF phải đọc được trước khi
 * tạo Hồ sơ.
 */
export const openDocuments = (paths: string[], ocrEngine: OcrChoice, personRedaction: PersonRedaction) =>
  invoke<OpenedCase>("open_documents", { paths, ocrEngine, personRedaction });

/** Mở một Hồ sơ đã lưu: mỗi Tài liệu một tab dùng chung Thực thể. */
export const openCase = (id: StoredCaseId, ocrEngine: OcrChoice) =>
  invoke<OpenedCase>("open_case", { id, ocrEngine });

/** Thêm Tài liệu vào Hồ sơ đang mở; PDF đã có thì chuyển sang tab của nó. */
export const addCaseDocuments = (id: StoredCaseId, paths: string[], ocrEngine: OcrChoice) =>
  invoke<OpenedCase>("add_case_documents", { case: id, paths, ocrEngine });

/** Gỡ Tài liệu của tab khỏi Hồ sơ (không Hoàn tác được). Trả về màn Duyệt sau khi gỡ. */
export const removeCaseDocument = (doc: TabId) => invoke<CaseView>("remove_case_document", { doc });

/** Các Hồ sơ đã lưu, mới sửa lên đầu. */
export const listCases = () => invoke<CaseSummary[]>("list_cases");

/** Tạo một Hồ sơ trống (tên do người dùng đặt). */
export const createCase = (name: string, personRedaction: PersonRedaction) =>
  invoke<StoredCaseId>("create_case", { name, personRedaction });

/** Đổi tên Hồ sơ. */
export const renameCase = (id: StoredCaseId, name: string) => invoke<void>("rename_case", { id, name });

/** Xoá Hồ sơ (bản sao PDF và công Duyệt mất theo; file gốc không bị xoá). */
export const deleteCase = (id: StoredCaseId) => invoke<void>("delete_case", { id });

/** Thư mục xuất lần trước của Hồ sơ (`null`: chưa xuất lần nào). */
export const lastExportDir = (id: StoredCaseId) => invoke<string | null>("last_export_dir", { id });

/** Số chỗ Chưa chắc theo từng Tài liệu của Hồ sơ đang mở. */
export interface DocUncertain {
  engine_doc: number;
  count: number;
}

/** Chỗ Chưa chắc của từng Tài liệu trong Hồ sơ (tab `doc` thuộc Hồ sơ đó). */
export const tabUncertainCounts = (doc: TabId) => invoke<DocUncertain[]>("tab_uncertain_counts", { doc });

/** Trạng thái xuất gộp của cả Hồ sơ (cho mỗi dòng ở màn danh sách). */
export interface CaseExportSummary {
  total: number;
  exported: number;
  modified: number;
}

/** Số Tài liệu đã xuất / đổi sau lần xuất của Hồ sơ, không cần mở tab. */
export const caseExportStatus = (id: StoredCaseId) => invoke<CaseExportSummary>("case_export_status", { id });

/** Trạng thái xuất của Tài liệu đang mở. */
export interface ExportStatus {
  exported: boolean;
  modified_since_export: boolean;
}

/** Chưa xuất / Đã xuất / Đã sửa sau lần xuất của Tài liệu đang mở. */
export const exportStatus = (doc: TabId) => invoke<ExportStatus>("export_status", { doc });

/** Cách che Người của một Hồ sơ: Che cả họ tên ("Người #1") hoặc Che Tên gọi ("Phạm Văn B"). */
export type PersonRedaction = "FullName" | "GivenName";
export const setPersonRedaction = (doc: TabId, style: PersonRedaction) =>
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
export const closeDocument = (doc: TabId) => invoke<void>("close_document", { doc });

export async function renderPage(doc: TabId, index: number, dpi: number): Promise<string> {
  const jpeg = await invoke<ArrayBuffer>("render_page", { doc, index, dpi });
  return URL.createObjectURL(new Blob([jpeg], { type: "image/jpeg" }));
}

export const entityTypes = () => invoke<EntityTypeInfo[]>("entity_types");
export const caseView = (doc: TabId) => invoke<CaseView>("case_view", { doc });
/**
 * Đề xuất che: thêm Đề xuất thuộc các Nhãn che `types` thành Thực thể rồi Che đồng
 * loạt, giữ nguyên Thực thể đã có. `seals`: đặt cả Vùng che Con dấu, chữ ký lên
 * các con dấu đỏ. OCR thất bại thì chỉ con dấu (`types` rỗng).
 */
export const suggest = (doc: TabId, types: EntityType[], seals: boolean) =>
  invoke<CaseView>("suggest", { doc, types, seals });

/** Một từ OCR trên trang. */
export interface WordView {
  index: number;
  text: string;
  bbox: Rect;
}

export const pageWords = (doc: TabId, page: number) => invoke<WordView[]>("page_words", { doc, page });
export const search = (doc: TabId, query: string, options: SearchOptions) =>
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
export const findEntities = (doc: TabId, query: string, kind: QueryKind) =>
  invoke<EntityMatch[]>("find_entities", { doc, query, kind });
/** Chi tiết cho Thực thể mới: Nhãn che tự đặt (Khác), Tên nhãn tuỳ chỉnh. */
export interface NewEntityDetails {
  category?: string;
  custom_label?: string;
}

/** `declined`: kết quả tìm kiếm đã bỏ chọn, để Che đồng loạt không gắn vào đó. */
export const addMentions = (
  doc: TabId,
  target: Target,
  mentions: Mention[],
  details?: NewEntityDetails,
  declined?: Mention[],
) => invoke<CaseView>("add_mentions", { doc, target, mentions, details: details ?? null, declined: declined ?? null });
export const removeEntity = (doc: TabId, id: EntityId) => invoke<CaseView>("remove_entity", { doc, id });
export const setKept = (doc: TabId, id: EntityId, kept: boolean) => invoke<CaseView>("set_kept", { doc, id, kept });
/** Giữ lại hay Che lại nhiều Thực thể cùng lúc (một bước Hoàn tác). */
export const setKeptMany = (doc: TabId, ids: EntityId[], kept: boolean) =>
  invoke<CaseView>("set_kept_many", { doc, ids, kept });
/** Xoá nhiều Thực thể cùng lúc (một bước Hoàn tác). */
export const removeEntities = (doc: TabId, ids: EntityId[]) => invoke<CaseView>("remove_entities", { doc, ids });
/** Đổi Nhãn che cho nhiều Thực thể cùng lúc (một bước Hoàn tác). */
export const setEntityTypeMany = (doc: TabId, ids: EntityId[], entityType: EntityType) =>
  invoke<CaseView>("set_entity_type_many", { doc, ids, entityType });
/** Gán vai trò tố tụng cho Thực thể (giao diện chỉ cho Người); rỗng thì xoá. Một lần gán là một bước Hoàn tác. */
export const setEntityRole = (doc: TabId, id: EntityId, role: string | null) =>
  invoke<CaseView>("set_entity_role", { doc, id, role });
/** Đặt màu che cho Thực thể (5 preset). Một lần đổi là một bước Hoàn tác. */
export const setEntityColor = (doc: TabId, id: EntityId, color: RedactionColor) =>
  invoke<CaseView>("set_entity_color", { doc, id, color });
/** Người chờ Tài liệu nhắc tới: tên + vai trò do người dùng ghi trước. */
export interface WantedPersonView {
  name: string;
  role: string | null;
}
/** Ghi tên một Người để chờ (dùng được khi Hồ sơ chưa có Tài liệu nào). Một lần ghi là một bước Hoàn tác. */
export const addWantedPerson = (doc: TabId, name: string, role: string | null) =>
  invoke<CaseView>("add_wanted_person", { doc, name, role });
/** Bỏ một người chờ. */
export const removeWantedPerson = (doc: TabId, name: string) => invoke<CaseView>("remove_wanted_person", { doc, name });
/** Đọc danh sách chờ của Hồ sơ (dùng khi Hồ sơ chưa có Tài liệu nào nên không có tab). */
export const fetchCaseWanted = (id: StoredCaseId) => invoke<WantedPersonView[]>("case_wanted", { case: id });
/** Ghi tên một Người để chờ cho cả Hồ sơ (dùng khi Hồ sơ chưa có Tài liệu nào). */
export const addCaseWanted = (id: StoredCaseId, name: string, role: string | null) =>
  invoke<WantedPersonView[]>("add_case_wanted", { case: id, name, role });
/** Bỏ một người chờ của cả Hồ sơ. */
export const removeCaseWanted = (id: StoredCaseId, name: string) => invoke<WantedPersonView[]>("remove_case_wanted", { case: id, name });
/** Gắn Vùng che vẽ tay `id` vào Thực thể (Vùng che rời danh sách vẽ tay). */
export const attachManualRegion = (doc: TabId, id: string, target: Target, details?: NewEntityDetails) =>
  invoke<CaseView>("attach_manual_region", { doc, id, target, details: details ?? null });
export const addManualRegion = (doc: TabId, region: ManualRegion) =>
  invoke<CaseView>("add_manual_region", { doc, region });
/** Gọi một lần khi thả chuột: kéo hay đổi cỡ là một bước Hoàn tác. */
export const updateManualRegion = (doc: TabId, region: ManualRegion) =>
  invoke<CaseView>("update_manual_region", { doc, region });
export const removeManualRegion = (doc: TabId, id: string) => invoke<CaseView>("remove_manual_region", { doc, id });
/** Xoá hết chỗ che: về như lúc vừa OCR xong, quên các chỗ đã xoá (một bước Hoàn tác). */
export const clear = (doc: TabId) => invoke<CaseView>("clear", { doc });
/** Hoàn tác, Làm lại một thao tác Duyệt; `changed_tabs`: các tab có Bản đã che đổi theo. */
export const undo = (doc: TabId) => invoke<ReviewChanged>("undo", { doc });
export const redo = (doc: TabId) => invoke<ReviewChanged>("redo", { doc });
export const removeMention = (doc: TabId, at: MentionRef) => invoke<CaseView>("remove_mention", { doc, at });
export const mergeEntities = (doc: TabId, from: EntityId, into: EntityId) =>
  invoke<CaseView>("merge_entities", { doc, from, into });
/** Gộp nhiều Thực thể `ids` vào `into` cùng lúc (một bước Hoàn tác). */
export const mergeEntitiesMany = (doc: TabId, ids: EntityId[], into: EntityId) =>
  invoke<CaseView>("merge_entities_many", { doc, ids, into });
export const splitEntity = (doc: TabId, id: EntityId, indices: number[]) =>
  invoke<CaseView>("split_entity", { doc, id, indices });
/** Sửa Thực thể: Nhãn che, Nhãn che tự đặt (chỉ Khác), Tên nhãn tuỳ chỉnh (`null`: Tên nhãn tự động). */
export interface EntityEdit {
  entityType: EntityType;
  category: string | null;
  customLabel: string | null;
}
/** Tên nhãn trùng thì báo lỗi và không đổi gì. */
export const editEntity = (doc: TabId, id: EntityId, edit: EntityEdit) =>
  invoke<CaseView>("edit_entity", { doc, id, ...edit });
/** Chọn Lần nhắc `at` là của Thực thể `to` (có thể chính Thực thể đang giữ nó): hết Chưa chắc. */
export const moveMention = (doc: TabId, at: MentionRef, to: EntityId) =>
  invoke<CaseView>("move_mention", { doc, at, to });

export const defaultGroundTruthPath = (input: string) => invoke<string>("default_ground_truth_path", { input });
export const saveGroundTruth = (doc: TabId, output: string) => invoke<void>("save_ground_truth", { doc, output });
/** Mở Dữ liệu chuẩn để sửa: thay mọi Thực thể, bật chế độ đánh dấu Dữ liệu chuẩn. */
export const openGroundTruth = (doc: TabId, input: string) => invoke<CaseView>("open_ground_truth", { doc, input });
/**
 * Bật, tắt chế độ đánh dấu Dữ liệu chuẩn (không phải một bước Hoàn tác). Chỉ bật
 * được khi Hồ sơ chưa có Thực thể nào.
 */
export const setMarkingGroundTruth = (doc: TabId, on: boolean) =>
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
export const exportRedacted = (doc: TabId, output: string, options: ExportOptions) =>
  invoke<void>("export_redacted", { doc, output, options });

/** Một file sẽ ghi khi "Xuất tất cả"; `exists`: đã có file trùng tên. */
export interface OutputTarget {
  path: string;
  exists: boolean;
}

/**
 * Bản đã che của `input` khi "Xuất tất cả" vào thư mục `dir`, cùng Bảng đối chiếu
 * định dạng `tableFormat` (khi Cài đặt bật xuất kèm).
 */
export const exportTarget = (dir: string, input: string, tableFormat: TableFormat | null) =>
  invoke<OutputTarget & { table: OutputTarget | null }>("export_target", { dir, input, tableFormat });

/** Định dạng file của Bảng đối chiếu. */
export type TableFormat = "Xlsx" | "Csv" | "Txt";

/** Bảng đối chiếu mặc định: `<tên gốc>_doi-chieu.<đuôi>` cạnh Tài liệu. */
export const defaultReferenceTablePath = (input: string, format: TableFormat) =>
  invoke<string>("default_reference_table_path", { input, format });

/** Xuất Bảng đối chiếu của Tài liệu `doc` (chứa Giá trị gốc); định dạng theo đuôi file. */
export const exportReferenceTable = (doc: TabId, output: string) =>
  invoke<void>("export_reference_table", { doc, output });

export interface ExportProgress {
  doc: TabId;
  done: number;
  total: number;
}

export async function onExportProgress(progress: (p: ExportProgress) => void): Promise<UnlistenFn> {
  return listen<ExportProgress>("export-progress", (e) => progress(e.payload));
}

export interface OcrProgress {
  doc: TabId;
  done: number;
  total: number;
}

export interface OcrFinished {
  doc: TabId;
  error: string | null;
}

/** Hàng đợi OCR: Tài liệu đang chạy và các Tài liệu đang chờ, theo thứ tự. */
export interface OcrQueue {
  running: TabId | null;
  waiting: TabId[];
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
