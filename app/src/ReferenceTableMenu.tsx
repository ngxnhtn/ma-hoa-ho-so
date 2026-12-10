// Các mục "Bảng đối chiếu" trong menu ⋯ của thanh công cụ: Nhãn và Giá trị gốc của
// mọi Thực thể ra Excel, CSV hay TXT. Mỗi định dạng một mục, để chọn rõ trên mọi
// hệ điều hành (hộp lưu của macOS không có chỗ chọn loại file).
import { save } from "@tauri-apps/plugin-dialog";
import { FileSpreadsheet, FileText, Table } from "lucide-react";
import { defaultReferenceTablePath, exportReferenceTable, type DocId, type TableFormat } from "./engine";
import { TABLE_FORMATS } from "./referenceTable";

interface Props {
  doc: DocId;
  documentPath: string;
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  /** Đóng menu chứa các mục này. */
  close(): void;
  /** Báo kết quả (thanh trạng thái). */
  onMessage(message: string): void;
}

const ICONS = { Xlsx: FileSpreadsheet, Csv: Table, Txt: FileText };

export function ReferenceTableMenuItems(p: Props) {
  async function onExport(format: TableFormat) {
    p.close();
    const f = TABLE_FORMATS.find((x) => x.id === format)!;
    const output = await save({
      title: `Xuất Bảng đối chiếu ra ${f.name}`,
      defaultPath: await defaultReferenceTablePath(p.documentPath, format),
      filters: [{ name: f.name, extensions: [f.extension] }],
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
    <>
      <div className="menu-label">Bảng đối chiếu</div>
      {TABLE_FORMATS.map((f) => {
        const Icon = ICONS[f.id];
        return (
          <button
            key={f.id}
            className="menu-item"
            role="menuitem"
            onClick={() => void onExport(f.id)}
            disabled={!p.caseReady}
            title={`Tên nhãn và Giá trị gốc của mọi Thực thể (giữ kín). ${f.hint}`}
          >
            <Icon size={16} />
            Xuất Bảng đối chiếu ra {f.name}…
          </button>
        );
      })}
    </>
  );
}
