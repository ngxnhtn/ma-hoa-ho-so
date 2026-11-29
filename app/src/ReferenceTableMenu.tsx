// Mục "Xuất bảng đối chiếu…" trong menu ⋯ của thanh công cụ: Nhãn và Giá trị gốc
// của mọi Thực thể ra XLSX, CSV hay TXT (theo đuôi file chọn trong hộp lưu).
import { save } from "@tauri-apps/plugin-dialog";
import { Table } from "lucide-react";
import { defaultReferenceTablePath, exportReferenceTable, type DocId } from "./engine";
import { TABLE_FILTERS } from "./referenceTable";

interface Props {
  doc: DocId;
  documentPath: string;
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  /** Đóng menu chứa mục này. */
  close(): void;
  /** Báo kết quả (thanh trạng thái). */
  onMessage(message: string): void;
}

export function ReferenceTableMenuItem(p: Props) {
  async function onExport() {
    p.close();
    const output = await save({
      title: "Xuất Bảng đối chiếu",
      defaultPath: await defaultReferenceTablePath(p.documentPath),
      filters: TABLE_FILTERS,
    });
    if (!output) return;
    try {
      await exportReferenceTable(p.doc, output);
      p.onMessage(`Đã xuất Bảng đối chiếu (chứa Giá trị gốc, cần giữ kín): ${output}`);
    } catch (e) {
      p.onMessage(`Không xuất được Bảng đối chiếu: ${e}`);
    }
  }

  return (
    <button
      className="menu-item"
      role="menuitem"
      onClick={() => void onExport()}
      disabled={!p.caseReady}
      title="Nhãn và Giá trị gốc của mọi Thực thể, ra Excel, CSV hay TXT. File chứa thông tin thật: giữ kín."
    >
      <Table size={16} />
      Xuất bảng đối chiếu…
    </button>
  );
}
