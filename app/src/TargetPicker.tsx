// Chọn Thực thể nhận Lần nhắc: Thực thể mới (Nhãn che + giá trị gốc) hoặc Thực thể có sẵn.
import { useEffect, useState } from "react";
import type { EntityId, EntityType, EntityTypeInfo, EntityView, NewEntityDetails, Target } from "./engine";

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** Giá trị gốc gợi ý cho Thực thể mới (ví dụ chữ vừa tìm). */
  suggestedValue: string;
  submitLabel: string;
  disabled?: boolean;
  /** Ném lỗi để báo cho người dùng. */
  onPick(target: Target, details?: NewEntityDetails): Promise<void>;
}

export function TargetPicker(p: Props) {
  const [kind, setKind] = useState<"new" | "existing">("new");
  const [entityType, setEntityType] = useState<EntityType>("Person");
  const [value, setValue] = useState(p.suggestedValue);
  const [existing, setExisting] = useState<EntityId | null>(null);
  const [category, setCategory] = useState("");
  const [customLabel, setCustomLabel] = useState("");
  const [message, setMessage] = useState("");

  useEffect(() => setValue(p.suggestedValue), [p.suggestedValue]);

  async function submit() {
    let target: Target;
    let details: NewEntityDetails | undefined;
    if (kind === "new") {
      if (!value.trim()) return setMessage("Nhập giá trị gốc của Thực thể.");
      if (entityType === "Other" && !category.trim()) return setMessage("Đặt Nhãn che tự đặt cho Khác (ví dụ: Trường học).");
      target = { New: { entity_type: entityType, value: value.trim() } };
      details = {
        category: entityType === "Other" ? category.trim() : undefined,
        custom_label: customLabel.trim() || undefined,
      };
    } else {
      if (existing === null || !p.entities.some((e) => e.id === existing)) return setMessage("Chọn một Thực thể.");
      target = { Existing: existing };
    }
    setMessage("");
    try {
      await p.onPick(target, details);
    } catch (e) {
      setMessage(`Không gắn được: ${e}`);
    }
  }

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
      <div className="segmented" role="radiogroup" aria-label="Gắn vào">
        <button role="radio" aria-checked={kind === "new"} onClick={() => setKind("new")}>
          Thực thể mới
        </button>
        <button
          role="radio"
          aria-checked={kind === "existing"}
          disabled={p.entities.length === 0}
          onClick={() => setKind("existing")}
        >
          Thực thể có sẵn
        </button>
      </div>
      {kind === "new" && (
        <>
          <div style={{ display: "flex", gap: 6 }}>
            <select
              className="field"
              value={entityType}
              onChange={(e) => setEntityType(e.target.value as EntityType)}
              aria-label="Nhãn che"
            >
              {p.entityTypes.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.name}
                </option>
              ))}
            </select>
            <input
              className="field"
              value={value}
              onChange={(e) => setValue(e.target.value)}
              placeholder="Giá trị gốc"
              aria-label="Giá trị gốc"
              style={{ flex: 1 }}
            />
          </div>
          {entityType === "Other" && (
            <input
              className="field"
              value={category}
              onChange={(e) => setCategory(e.target.value)}
              placeholder="Nhãn che tự đặt, ví dụ: Trường học"
              aria-label="Nhãn che tự đặt"
            />
          )}
          <input
            className="field"
            value={customLabel}
            onChange={(e) => setCustomLabel(e.target.value)}
            placeholder="Tên nhãn tuỳ chỉnh (để trống: Tên nhãn tự động)"
            aria-label="Tên nhãn tuỳ chỉnh"
            title="Chữ hiện nguyên văn trên Bản đã che"
          />
        </>
      )}
      {kind === "existing" && (
        <select
          className="field"
          value={existing ?? ""}
          onChange={(e) => setExisting(Number(e.target.value))}
          aria-label="Thực thể có sẵn"
        >
          <option value="" disabled>
            Chọn Thực thể…
          </option>
          {p.entities.map((e) => (
            <option key={e.id} value={e.id}>
              {e.label ?? "Giữ lại"} — {e.value}
            </option>
          ))}
        </select>
      )}
      <button className="btn btn-primary btn-block" onClick={() => void submit()} disabled={p.disabled}>
        {p.submitLabel}
      </button>
      {message && <p className="error-text">{message}</p>}
    </div>
  );
}
