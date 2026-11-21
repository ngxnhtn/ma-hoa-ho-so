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
  | "BirthDate"
  | "Contact"
  | "LicensePlate"
  | "BankAccount"
  | "Organization";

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
  label: string;
  value: string;
  mention_count: number;
  first_page: number;
}

/** Vùng che kèm Nhãn của Thực thể (`null` với Vùng che vẽ tay). */
export interface LabeledRegion {
  region: RedactionRegion;
  label: string | null;
}

export interface CaseView {
  entities: EntityView[];
  regions: LabeledRegion[];
}

export interface OpenedDocument {
  generation: number;
  pages: PageInfo[];
}

export const openDocument = (path: string) => invoke<OpenedDocument>("open_document", { path });

export async function renderPage(index: number, dpi: number): Promise<string> {
  const png = await invoke<ArrayBuffer>("render_page", { index, dpi });
  return URL.createObjectURL(new Blob([png], { type: "image/png" }));
}

export const entityTypes = () => invoke<EntityTypeInfo[]>("entity_types");
export const caseView = () => invoke<CaseView>("case_view");
export const search = (query: string, options: SearchOptions) => invoke<SearchResult[]>("search", { query, options });
export const addMentions = (target: Target, mentions: Mention[]) =>
  invoke<CaseView>("add_mentions", { target, mentions });
export const removeEntity = (id: EntityId) => invoke<CaseView>("remove_entity", { id });

export const defaultOutputPath = (input: string) => invoke<string>("default_output_path", { input });

export const exportRedacted = (regions: RedactionRegion[], output: string) =>
  invoke<void>("export_redacted", {
    regions: regions.map(({ page, x, y, width, height }) => ({ page, x, y, width, height })),
    output,
  });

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
