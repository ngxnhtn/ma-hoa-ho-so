// Thẻ "Đang chọn" ở đầu cột phải: thao tác trên thứ đang chọn trên trang. Với
// Vùng che vẽ tay: gắn Nhãn che Con dấu, chữ ký, gắn vào Thực thể, hoặc xoá; với
// một Lần nhắc: bỏ Lần nhắc.
import { MousePointer2, SquareDashed, Trash2, X } from "lucide-react";
import { TargetPicker } from "./TargetPicker";
import { SEAL_COLOR } from "./entityTypeColors";
import {
  SEAL_LABEL,
  type EntityTypeInfo,
  type EntityView,
  type ManualRegion,
  type MentionRef,
  type NewEntityDetails,
  type Target,
} from "./engine";

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** Vùng che vẽ tay đang chọn, nếu có. */
  region: ManualRegion | null;
  selectedMention: MentionRef | null;
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  onAttach(target: Target, details?: NewEntityDetails): Promise<void>;
  onDeleteRegion(): void;
  /** Gắn hay bỏ Nhãn che Con dấu, chữ ký cho Vùng che vẽ tay đang chọn. */
  onSealChange(seal: boolean): void;
  onRemoveMention(): Promise<void>;
}

export function SelectionPanel(p: Props) {
  if (p.region) {
    return (
      <section className="card selection-card" aria-label="Vùng che vẽ tay đang chọn">
        <div className="card-title">
          <SquareDashed size={14} />
          Đang chọn · Vùng che vẽ tay
        </div>
        <label className="check" style={{ marginBottom: 6 }} title={`Bản đã che in “${SEAL_LABEL}”, không đánh số`}>
          <input type="checkbox" checked={p.region.seal ?? false} onChange={(e) => p.onSealChange(e.target.checked)} />
          <span className="type-dot" style={{ background: SEAL_COLOR }} />
          {SEAL_LABEL}
        </label>
        <p className="hint" style={{ marginBottom: 8 }}>
          Che hình con dấu, chữ ký thì đánh dấu ô trên. Che chữ thì gắn vào Thực thể để có Tên nhãn. Không làm gì thì
          vẫn bị che, là ô đen không chữ.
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
