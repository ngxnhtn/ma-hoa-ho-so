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

export type EntityType =
  | "Person"
  | "Address"
  | "IdNumber"
  | "DocumentNumber"
  | "BirthDate"
  | "Contact"
  | "LicensePlate"
  | "BankAccount"
  | "Organization"
  | "Jurisdiction"
  | "Other";

export type EntityId = number;

/** Loại thực thể kèm tên hiển thị (phần chữ của Nhãn). */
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
  /** Giữ lại: không che, không chiếm số Nhãn. */
  kept: boolean;
  /** Sinh ra từ Đề xuất của nhận diện tự động. */
  suggested: boolean;
  /** `null` khi Giữ lại. */
  label: string | null;
  /** Tên loại tự đặt (Loại Khác). */
  category: string | null;
  /** Nhãn tuỳ chỉnh (khi có, `label` chính là nó). */
  custom_label: string | null;
  value: string;
  mention_count: number;
  first_page: number;
  /** Theo thứ tự đọc; vị trí trong mảng là `MentionRef.index`. */
  mentions: MentionView[];
  /** Số Lần nhắc Cần duyệt. */
  needs_review: number;
}

export interface MentionView {
  text: string;
  page: number;
  /** Lan truyền không chắc Lần nhắc này thuộc Thực thể (ví dụ hai người trùng tên gọi). */
  needs_review: boolean;
}

/** Chỉ tới một Lần nhắc: Thực thể và vị trí trong danh sách Lần nhắc của nó. */
export interface MentionRef {
  entity: EntityId;
  index: number;
}

/** Vùng che kèm Nhãn và Lần nhắc sở hữu nó (`null` với Vùng che vẽ tay chưa gắn). */
export interface LabeledRegion {
  region: RedactionRegion;
  label: string | null;
  mention: MentionRef | null;
}

export interface CaseView {
  entities: EntityView[];
  regions: LabeledRegion[];
  /** Vị trí các Lần nhắc của Thực thể Giữ lại: chỉ đánh dấu, không che. */
  kept_regions: LabeledRegion[];
}

export interface OpenedDocument {
  generation: number;
  pages: PageInfo[];
}

/** `suggest`: tự biến Đề xuất thành Thực thể khi OCR xong. */
/** `suggest`: các Loại cần Đề xuất khi OCR xong; `null`: không Đề xuất. */
export const openDocument = (path: string, suggest: EntityType[] | null) =>
  invoke<OpenedDocument>("open_document", { path, suggest });

export async function renderPage(index: number, dpi: number): Promise<string> {
  const jpeg = await invoke<ArrayBuffer>("render_page", { index, dpi });
  return URL.createObjectURL(new Blob([jpeg], { type: "image/jpeg" }));
}

export const entityTypes = () => invoke<EntityTypeInfo[]>("entity_types");
export const caseView = () => invoke<CaseView>("case_view");
/** Thêm Đề xuất thuộc các Loại `types` thành Thực thể rồi Lan truyền, giữ nguyên Thực thể đã có. */
export const suggest = (types: EntityType[]) => invoke<CaseView>("suggest", { types });

/** Một từ OCR trên trang. */
export interface WordView {
  index: number;
  text: string;
  bbox: Rect;
}

export const pageWords = (page: number) => invoke<WordView[]>("page_words", { page });
export const search = (query: string, options: SearchOptions) => invoke<SearchResult[]>("search", { query, options });
/** Chi tiết cho Thực thể mới: tên loại (Loại Khác), Nhãn tuỳ chỉnh. */
export interface NewEntityDetails {
  category?: string;
  custom_label?: string;
}

/** `declined`: kết quả tìm kiếm đã bỏ chọn, để Lan truyền không gắn vào đó. */
export const addMentions = (target: Target, mentions: Mention[], details?: NewEntityDetails, declined?: Mention[]) =>
  invoke<CaseView>("add_mentions", { target, mentions, details: details ?? null, declined: declined ?? null });
export const removeEntity = (id: EntityId) => invoke<CaseView>("remove_entity", { id });
export const setKept = (id: EntityId, kept: boolean) => invoke<CaseView>("set_kept", { id, kept });
export const addRegion = (target: Target, region: RedactionRegion, details?: NewEntityDetails) =>
  invoke<CaseView>("add_region", { target, region: plainRegion(region), details: details ?? null });
export const removeMention = (at: MentionRef) => invoke<CaseView>("remove_mention", { at });
export const mergeEntities = (from: EntityId, into: EntityId) => invoke<CaseView>("merge_entities", { from, into });
export const splitEntity = (id: EntityId, indices: number[]) => invoke<CaseView>("split_entity", { id, indices });
/** Sửa Thực thể: Loại, Tên loại (chỉ Loại Khác), Nhãn tuỳ chỉnh (`null`: Nhãn tự động). */
export interface EntityEdit {
  entityType: EntityType;
  category: string | null;
  customLabel: string | null;
}
/** Nhãn trùng thì báo lỗi và không đổi gì. */
export const editEntity = (id: EntityId, edit: EntityEdit) => invoke<CaseView>("edit_entity", { id, ...edit });
export const markReviewed = (at: MentionRef) => invoke<CaseView>("mark_reviewed", { at });

export const defaultGroundTruthPath = (input: string) => invoke<string>("default_ground_truth_path", { input });
export const saveGroundTruth = (output: string) => invoke<void>("save_ground_truth", { output });
export const openGroundTruth = (input: string) => invoke<CaseView>("open_ground_truth", { input });

/** Chỉ các trường engine hiểu (bỏ `id` của giao diện). */
function plainRegion({ page, x, y, width, height }: RedactionRegion): RedactionRegion {
  return { page, x, y, width, height };
}

export const defaultOutputPath = (input: string) => invoke<string>("default_output_path", { input });

export const exportRedacted = (regions: RedactionRegion[], output: string) =>
  invoke<void>("export_redacted", { regions: regions.map(plainRegion), output });

export interface ExportProgress {
  done: number;
  total: number;
}

export async function onExportProgress(progress: (p: ExportProgress) => void): Promise<UnlistenFn> {
  return listen<ExportProgress>("export-progress", (e) => progress(e.payload));
}

export interface OcrProgress {
  generation: number;
  done: number;
  total: number;
}

export interface OcrFinished {
  generation: number;
  error: string | null;
}

export async function onOcrEvents(
  progress: (p: OcrProgress) => void,
  finished: (f: OcrFinished) => void,
): Promise<UnlistenFn> {
  const a = await listen<OcrProgress>("ocr-progress", (e) => progress(e.payload));
  const b = await listen<OcrFinished>("ocr-finished", (e) => finished(e.payload));
  return () => {
    a();
    b();
  };
}
