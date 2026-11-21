// Thao tác trên thứ đang chọn: gắn Vùng che vẽ tay vào Thực thể, hoặc bỏ một Lần nhắc.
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
  onRemoveMention(): Promise<void>;
}

export function SelectionPanel(p: Props) {
  if (p.regionSelected) {
    return (
      <section style={{ display: "flex", flexDirection: "column", gap: 6 }}>
        <h3 style={{ margin: 0, fontSize: 15 }}>Vùng che vẽ tay đã chọn</h3>
        <p style={{ margin: 0, fontSize: 13, color: "#555" }}>
          Gắn vào một Thực thể để Vùng che có Nhãn (dùng cho chỗ OCR đọc sai, không tìm được).
        </p>
        {p.caseReady ? (
          <TargetPicker
            entityTypes={p.entityTypes}
            entities={p.entities}
            suggestedValue=""
            submitLabel="Gắn Vùng che"
            onPick={p.onAttach}
          />
        ) : (
          <p style={{ margin: 0, fontSize: 13 }}>Chờ OCR xong để gắn vào Thực thể.</p>
        )}
      </section>
    );
  }
  if (p.selectedMention) {
    const at = p.selectedMention;
    const e = p.entities.find((x) => x.id === at.entity);
    if (!e) return null;
    return (
      <section style={{ display: "flex", flexDirection: "column", gap: 6 }}>
        <h3 style={{ margin: 0, fontSize: 15 }}>Lần nhắc đã chọn</h3>
        <div style={{ fontSize: 13 }}>
          <b>{e.label ?? "Giữ lại"}</b> — {e.value} (Lần nhắc {at.index + 1}/{e.mention_count})
        </div>
        <button onClick={() => void p.onRemoveMention()}>Bỏ Lần nhắc này (không che chỗ này nữa)</button>
      </section>
    );
  }
  return null;
}
