// Tên nhãn của một Thực thể trong ô màu như ô che trên trang; Thực thể Giữ lại
// thì là chữ "Giữ lại" viền nhạt.
import type { EntityView } from "./engine";
import { redactionColor } from "./redactionColors";

export function LabelChip({ entity: e }: { entity: EntityView }) {
  if (e.kept) {
    return (
      <span className="label-chip kept" title="Giữ lại: không che">
        Giữ lại
      </span>
    );
  }
  const c = redactionColor(e.color);
  return (
    <span
      className={`label-chip${e.custom_label ? " custom" : ""}`}
      style={{ background: c.fill, color: c.text }}
      title={e.custom_label ? `Tên nhãn tuỳ chỉnh: ${e.label}` : `Tên nhãn: ${e.label}`}
    >
      {e.label}
    </span>
  );
}
