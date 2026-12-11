// Tên nhãn của một Thực thể trong ô tối như ô che trên trang; Thực thể Giữ lại
// thì là chữ "Giữ lại" viền nhạt.
import type { EntityView } from "./engine";

export function LabelChip({ entity: e }: { entity: EntityView }) {
  if (e.kept) {
    return (
      <span className="label-chip kept" title="Giữ lại: không che">
        Giữ lại
      </span>
    );
  }
  return (
    <span
      className={`label-chip${e.custom_label ? " custom" : ""}`}
      title={e.custom_label ? `Tên nhãn tuỳ chỉnh: ${e.label}` : `Tên nhãn: ${e.label}`}
    >
      {e.label}
    </span>
  );
}
