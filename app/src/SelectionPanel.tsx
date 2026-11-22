// Thẻ "Đang chọn" ở đầu cột phải: thao tác trên thứ đang chọn trên trang. Với
// Vùng che vẽ tay: gắn vào Thực thể, hoặc xoá; với một Lần nhắc: bỏ Lần nhắc.
import { MousePointer2, SquareDashed, Trash2, X } from "lucide-react";
import { TargetPicker } from "./TargetPicker";
import type { EntityTypeInfo, EntityView, MentionRef, NewEntityDetails, Target } from "./engine";

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** Có Vùng che vẽ tay đang chọn. */
  regionSelected: boolean;
  selectedMention: MentionRef | null;
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  onAttach(target: Target, details?: NewEntityDetails): Promise<void>;
  onDeleteRegion(): void;
  onRemoveMention(): Promise<void>;
}

export function SelectionPanel(p: Props) {
  if (p.regionSelected) {
    return (
      <section className="card selection-card" aria-label="Vùng che vẽ tay đang chọn">
        <div className="card-title">
          <SquareDashed size={14} />
          Đang chọn · Vùng che vẽ tay
        </div>
        <p className="hint" style={{ marginBottom: 8 }}>
          Gắn vào Thực thể để có Nhãn. Không gắn thì vẫn bị che, chỉ là không có Nhãn.
        </p>
        {p.caseReady ? (
          <TargetPicker
            entityTypes={p.entityTypes}
            entities={p.entities}
            suggestedValue=""
            submitLabel="Gắn vào Thực thể"
            onPick={p.onAttach}
          />
        ) : (
          <p className="hint">Chờ OCR xong để gắn vào Thực thể.</p>
        )}
        <div className="actions" style={{ marginTop: 8 }}>
          <button className="btn btn-danger btn-sm" onClick={p.onDeleteRegion} title="Xoá Vùng che này (Delete)">
            <Trash2 size={14} />
            Xoá Vùng che
          </button>
        </div>
      </section>
    );
  }
  if (p.selectedMention) {
    const at = p.selectedMention;
    const e = p.entities.find((x) => x.id === at.entity);
    if (!e) return null;
    return (
      <section className="card selection-card" aria-label="Lần nhắc đang chọn">
        <div className="card-title">
          <MousePointer2 size={14} />
          Đang chọn · Lần nhắc {at.index + 1}/{e.mention_count}
        </div>
        <div style={{ marginBottom: 8 }}>
          <b>{e.label ?? "Giữ lại"}</b> <span className="muted">· {e.value}</span>
        </div>
        <button className="btn btn-sm" onClick={() => void p.onRemoveMention()} title="Chỗ này không bị che nữa">
          <X size={14} />
          Bỏ Lần nhắc này
        </button>
      </section>
    );
  }
  return null;
}
