// Dữ liệu chuẩn: lưu các Thực thể đã đánh dấu thành `<tên>.truth.json`, hoặc mở lại để sửa.
import { useState } from "react";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { defaultGroundTruthPath, openGroundTruth, saveGroundTruth, type CaseView, type DocId } from "./engine";

interface Props {
  doc: DocId;
  documentPath: string;
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  /** Số Vùng che vẽ tay chưa gắn Thực thể (không vào dữ liệu chuẩn). */
  unattached: number;
  onSaved(): void;
  onOpened(view: CaseView): void;
}

export function GroundTruthPanel(p: Props) {
  const [message, setMessage] = useState("");

  async function onSave() {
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
      setMessage(`Đã lưu: ${output}`);
    } catch (e) {
      setMessage(`Không lưu được: ${e}`);
    }
  }

  async function onOpen() {
    const input = await open({ multiple: false, filters: [{ name: "Dữ liệu chuẩn", extensions: ["json"] }] });
    if (!input) return;
    const go = await ask("Mở dữ liệu chuẩn sẽ thay mọi Thực thể đang có. Tiếp tục?", {
      title: "Mở dữ liệu chuẩn",
      kind: "warning",
    });
    if (!go) return;
    try {
      p.onOpened(await openGroundTruth(p.doc, input));
      setMessage(`Đã mở: ${input}`);
    } catch (e) {
      setMessage(`Không mở được: ${e}`);
    }
  }

  return (
    <section style={{ display: "flex", flexDirection: "column", gap: 6 }}>
      <h3 style={{ margin: 0, fontSize: 15 }}>Dữ liệu chuẩn</h3>
      <div style={{ display: "flex", gap: 6 }}>
        <button onClick={() => void onSave()} disabled={!p.caseReady}>
          Lưu…
        </button>
        <button onClick={() => void onOpen()} disabled={!p.caseReady}>
          Mở để sửa…
        </button>
      </div>
      {message && <div style={{ fontSize: 13, color: "#555", wordBreak: "break-all" }}>{message}</div>}
    </section>
  );
}
