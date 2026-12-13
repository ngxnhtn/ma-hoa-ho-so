// Dữ liệu chuẩn: bật chế độ đánh dấu Dữ liệu chuẩn (không Đề xuất, không Che
// đồng loạt), lưu các Thực thể đã đánh dấu thành `<tên>.truth.json`, hoặc mở
// lại để sửa. Là các mục trong menu ⋯ của thanh công cụ (công cụ đo, ít dùng).
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Save, Square, SquareCheck } from "lucide-react";
import {
  defaultGroundTruthPath,
  openGroundTruth,
  saveGroundTruth,
  setMarkingGroundTruth,
  type CaseView,
  type TabId,
} from "./engine";

/** Chế độ đánh dấu Dữ liệu chuẩn làm gì (chú thích trên thanh công cụ và menu). */
export const MARKING_HINT = "Đang đánh dấu Dữ liệu chuẩn: không Đề xuất, không Che đồng loạt";

interface Props {
  doc: TabId;
  documentPath: string;
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  /** Đang đánh dấu Dữ liệu chuẩn. */
  marking: boolean;
  /** Số Thực thể của Hồ sơ: đã có thì không bật được chế độ đánh dấu. */
  entities: number;
  /** Số Tài liệu của Hồ sơ: Dữ liệu chuẩn chỉ dùng được với Hồ sơ một Tài liệu. */
  documents: number;
  /** Số Vùng che vẽ tay chưa gắn Thực thể (không vào Dữ liệu chuẩn). */
  unattached: number;
  /** Đóng menu chứa các mục này. */
  close(): void;
  onSaved(): void;
  onOpened(view: CaseView): void;
  onMarkingChanged(view: CaseView): void;
  /** Báo kết quả (thanh trạng thái). */
  onMessage(message: string): void;
}

export function GroundTruthMenuItems(p: Props) {
  async function onSave() {
    p.close();
    const warnings = [
      ...(p.marking
        ? []
        : ["Tài liệu này không đánh dấu ở chế độ Dữ liệu chuẩn (có thể đã Đề xuất hoặc Che đồng loạt)."]),
      ...(p.unattached > 0
        ? [`Còn ${p.unattached} Vùng che vẽ tay chưa gắn Thực thể; chúng sẽ không có trong Dữ liệu chuẩn.`]
        : []),
    ];
    if (warnings.length > 0) {
      const go = await ask(`${warnings.join("\n\n")}\n\nVẫn lưu?`, { title: "Lưu Dữ liệu chuẩn", kind: "warning" });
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
      p.onMessage(`Đã lưu Dữ liệu chuẩn: ${output}`);
    } catch (e) {
      p.onMessage(`Không lưu được Dữ liệu chuẩn: ${e}`);
    }
  }

  async function onOpen() {
    p.close();
    const input = await open({ multiple: false, filters: [{ name: "Dữ liệu chuẩn", extensions: ["json"] }] });
    if (!input) return;
    const go = await ask("Mở Dữ liệu chuẩn sẽ thay mọi Thực thể đang có (Hoàn tác được). Tiếp tục?", {
      title: "Mở Dữ liệu chuẩn",
      kind: "warning",
    });
    if (!go) return;
    try {
      p.onOpened(await openGroundTruth(p.doc, input));
      p.onMessage(`Đã mở Dữ liệu chuẩn: ${input}`);
    } catch (e) {
      p.onMessage(`Không mở được Dữ liệu chuẩn: ${e}`);
    }
  }

  async function onToggleMarking() {
    p.close();
    try {
      p.onMarkingChanged(await setMarkingGroundTruth(p.doc, !p.marking));
      p.onMessage(p.marking ? "Đã tắt đánh dấu Dữ liệu chuẩn" : MARKING_HINT);
    } catch (e) {
      p.onMessage(`${e}`);
    }
  }

  /** Bật được khi chưa có Thực thể nào và Hồ sơ chỉ có một Tài liệu; tắt thì lúc nào cũng được. */
  const blocked = !p.marking && p.entities > 0;
  const multiDoc = p.documents > 1;
  const whyDisabled = !p.caseReady
    ? "Chờ OCR xong"
    : multiDoc
      ? "Dữ liệu chuẩn chỉ dùng được trong Hồ sơ có đúng một Tài liệu"
      : blocked
        ? "Hoàn tác hoặc xoá hết Thực thể trước"
        : "Không Đề xuất, không Che đồng loạt: mọi Lần nhắc do người đánh dấu chọn";

  return (
    <>
      <div className="menu-label">Dữ liệu chuẩn</div>
      <button
        className="menu-item"
        role="menuitemcheckbox"
        aria-checked={p.marking}
        onClick={() => void onToggleMarking()}
        disabled={!p.caseReady || blocked || multiDoc}
        title={whyDisabled}
      >
        {p.marking ? <SquareCheck size={16} /> : <Square size={16} />}
        Đánh dấu Dữ liệu chuẩn
      </button>
      <button className="menu-item" role="menuitem" onClick={() => void onSave()} disabled={!p.caseReady || multiDoc} title={multiDoc ? whyDisabled : undefined}>
        <Save size={16} />
        Lưu Dữ liệu chuẩn…
      </button>
      <button className="menu-item" role="menuitem" onClick={() => void onOpen()} disabled={!p.caseReady || multiDoc} title={multiDoc ? whyDisabled : undefined}>
        <FolderOpen size={16} />
        Mở Dữ liệu chuẩn để sửa…
      </button>
    </>
  );
}
