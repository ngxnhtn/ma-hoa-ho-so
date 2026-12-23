// Thẻ "Đang chọn" ở đầu cột phải, cho Vùng che vẽ tay đang chọn trên trang: gắn
// Nhãn che Con dấu, chữ ký, gắn vào Thực thể, hoặc xoá. (Lần nhắc đang chọn thì
// hiện ở màn chi tiết Thực thể của nó.)
import { SquareDashed, Trash2 } from "lucide-react";
import { TargetPicker } from "./TargetPicker";
import { SEAL_COLOR } from "./entityTypeColors";
import {
  SEAL_LABEL,
  type EntityTypeInfo,
  type EntityView,
  type ManualRegion,
  type NewEntityDetails,
  type Target,
} from "./engine";

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** Vùng che vẽ tay đang chọn, nếu có. */
  region: ManualRegion | null;
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  onAttach(target: Target, details?: NewEntityDetails): Promise<void>;
  onDeleteRegion(): void;
  /** Gắn hay bỏ Nhãn che Con dấu, chữ ký cho Vùng che vẽ tay đang chọn. */
  onSealChange(seal: boolean): void;
}

export function SelectionPanel(p: Props) {
  if (p.region) {
    return (
      <section className="card selection-card" aria-label="Vùng che vẽ tay đang chọn">
        <div className="card-title">
          <SquareDashed size={14} />
          Đang chọn · Vùng che vẽ tay
        </div>
        <label
          className="check"
          style={{ marginBottom: 6 }}
          title={`Tẩy mực đỏ trong vùng thành màu giấy, không in “${SEAL_LABEL}”`}
        >
          <input type="checkbox" checked={p.region.seal ?? false} onChange={(e) => p.onSealChange(e.target.checked)} />
          <span className="type-dot" style={{ background: SEAL_COLOR }} />
          {SEAL_LABEL}
        </label>
        <p className="hint" style={{ marginBottom: 8 }}>
          Đánh dấu ô trên để tẩy mực đỏ (con dấu, chữ ký) trong vùng thành màu giấy; chữ đen bên dưới vẫn đọc được.
          Che chữ thì gắn vào Thực thể để có Tên nhãn. Không làm gì thì vẫn bị che, là ô đen không chữ.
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
  return null;
}
