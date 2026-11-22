// Dữ liệu chuẩn: lưu các Thực thể đã đánh dấu thành `<tên>.truth.json`, hoặc mở
// lại để sửa. Là các mục trong menu ⋯ của thanh công cụ (công cụ đo, ít dùng).
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Save } from "lucide-react";
import { defaultGroundTruthPath, openGroundTruth, saveGroundTruth, type CaseView, type DocId } from "./engine";

interface Props {
  doc: DocId;
  documentPath: string;
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  /** Số Vùng che vẽ tay chưa gắn Thực thể (không vào dữ liệu chuẩn). */
  unattached: number;
  /** Đóng menu chứa các mục này. */
  close(): void;
  onSaved(): void;
  onOpened(view: CaseView): void;
  /** Báo kết quả (thanh trạng thái). */
  onMessage(message: string): void;
}

export function GroundTruthMenuItems(p: Props) {
  async function onSave() {
    p.close();
    if (p.unattached > 0) {
      const go = await ask(
        `Còn ${p.unattached} Vùng che vẽ tay chưa gắn Thực thể; chúng sẽ không có trong dữ liệu chuẩn. Vẫn lưu?`,
        { title: "Lưu dữ liệu chuẩn", kind: "warning" },
      );
      if (!go) return;
    }
    const output = await save({
      defaultPath: await defaultGroundTruthPath(p.documentPath),
      filters: [{ name: "Dữ liệu chuẩn", extensions: ["json"] }],
    });
    if (!output) return;
    try {
      await saveGroundTruth(p.doc, output);
      p.onSaved();
      p.onMessage(`Đã lưu dữ liệu chuẩn: ${output}`);
    } catch (e) {
      p.onMessage(`Không lưu được dữ liệu chuẩn: ${e}`);
    }
  }

  async function onOpen() {
    p.close();
    const input = await open({ multiple: false, filters: [{ name: "Dữ liệu chuẩn", extensions: ["json"] }] });
    if (!input) return;
    const go = await ask("Mở dữ liệu chuẩn sẽ thay mọi Thực thể đang có (Hoàn tác được). Tiếp tục?", {
      title: "Mở dữ liệu chuẩn",
      kind: "warning",
    });
    if (!go) return;
    try {
      p.onOpened(await openGroundTruth(p.doc, input));
      p.onMessage(`Đã mở dữ liệu chuẩn: ${input}`);
    } catch (e) {
      p.onMessage(`Không mở được dữ liệu chuẩn: ${e}`);
    }
  }

  return (
    <>
      <div className="menu-label">Dữ liệu chuẩn</div>
      <button className="menu-item" role="menuitem" onClick={() => void onSave()} disabled={!p.caseReady}>
        <Save size={16} />
        Lưu dữ liệu chuẩn…
      </button>
      <button className="menu-item" role="menuitem" onClick={() => void onOpen()} disabled={!p.caseReady}>
        <FolderOpen size={16} />
        Mở dữ liệu chuẩn để sửa…
      </button>
    </>
  );
}
