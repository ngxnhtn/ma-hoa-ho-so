// Lời gọi sang engine qua Tauri. Toạ độ Vùng che luôn tính bằng điểm PDF, gốc trên-trái.
import { invoke } from "@tauri-apps/api/core";

export interface PageInfo {
  width_pt: number;
  height_pt: number;
  native_dpi: number;
}

export interface RedactionRegion {
  page: number;
  x: number;
  y: number;
  width: number;
  height: number;
}

export const openDocument = (path: string) => invoke<PageInfo[]>("open_document", { path });

export async function renderPage(index: number, dpi: number): Promise<string> {
  const png = await invoke<ArrayBuffer>("render_page", { index, dpi });
  return URL.createObjectURL(new Blob([png], { type: "image/png" }));
}

export const defaultOutputPath = (input: string) => invoke<string>("default_output_path", { input });

export const exportRedacted = (regions: RedactionRegion[], output: string) =>
  invoke<void>("export_redacted", { regions, output });
