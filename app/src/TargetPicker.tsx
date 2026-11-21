// Chọn Thực thể nhận Lần nhắc: Thực thể mới (Loại + giá trị gốc) hoặc Thực thể có sẵn.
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
      if (entityType === "Other" && !category.trim()) return setMessage("Đặt tên cho loại Khác (ví dụ: Trường học).");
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
    <fieldset style={{ display: "flex", flexDirection: "column", gap: 4, fontSize: 13 }}>
      <legend>Gắn vào</legend>
      <label>
        <input type="radio" checked={kind === "new"} onChange={() => setKind("new")} /> Thực thể mới
      </label>
      {kind === "new" && (
        <div style={{ display: "flex", gap: 4 }}>
          <select value={entityType} onChange={(e) => setEntityType(e.target.value as EntityType)}>
            {p.entityTypes.map((t) => (
              <option key={t.id} value={t.id}>
                {t.name}
              </option>
            ))}
          </select>
          <input
            value={value}
            onChange={(e) => setValue(e.target.value)}
            placeholder="Giá trị gốc"
            title="Giá trị gốc"
            style={{ flex: 1 }}
          />
        </div>
      )}
      {kind === "new" && entityType === "Other" && (
        <input value={category} onChange={(e) => setCategory(e.target.value)} placeholder="Tên loại, ví dụ: Trường học" />
      )}
      {kind === "new" && (
        <input
          value={customLabel}
          onChange={(e) => setCustomLabel(e.target.value)}
          placeholder="Nhãn tuỳ chỉnh (để trống: tự đánh số)"
          title="Chữ hiện nguyên văn trên Bản đã che"
        />
      )}
      <label>
        <input
          type="radio"
          checked={kind === "existing"}
          disabled={p.entities.length === 0}
          onChange={() => setKind("existing")}
        />{" "}
        Thực thể có sẵn
      </label>
      {kind === "existing" && (
        <select value={existing ?? ""} onChange={(e) => setExisting(Number(e.target.value))}>
          <option value="" disabled>
            Chọn…
          </option>
          {p.entities.map((e) => (
            <option key={e.id} value={e.id}>
              {e.label ?? "Giữ lại"} — {e.value}
            </option>
          ))}
        </select>
      )}
      <button onClick={() => void submit()} disabled={p.disabled}>
        {p.submitLabel}
      </button>
      {message && <div style={{ color: "#b91c1c" }}>{message}</div>}
    </fieldset>
  );
}
