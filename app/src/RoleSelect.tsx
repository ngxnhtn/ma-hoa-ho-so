// Chọn vai trò tố tụng cho một Người: bộ sẵn, hoặc gõ vai trò khác. Đổi là
// lưu ngay (một bước Hoàn tác). Vai trò chỉ để tổ chức và tìm, không đổi cách
// che hay Tên nhãn.
import { useId, useState } from "react";
import { ROLE_PRESETS } from "./roles";

const CUSTOM_VALUE = "__vai-tro-khac__";

export function RoleSelect({
  value,
  onChange,
  id,
}: {
  /** Vai trò hiện tại; `null`: chưa gán. */
  value: string | null;
  onChange(role: string | null): void;
  id?: string;
}) {
  const autoId = useId();
  const [customizing, setCustomizing] = useState(false);
  const [draft, setDraft] = useState("");
  if (!customizing) {
    const known = value && !ROLE_PRESETS.includes(value) ? [value] : [];
    return (
      <select
        id={id ?? autoId}
        className="field field-sm role-select"
        value={value ?? ""}
        onChange={(ev) => {
          const v = ev.target.value;
          if (v === CUSTOM_VALUE) {
            setDraft("");
            setCustomizing(true);
            return;
          }
          onChange(v || null);
        }}
        aria-label="Vai trò"
        title={
          value
            ? `Vai trò: ${value} (chỉ để tổ chức và tìm)`
            : "Chưa có vai trò — chọn vai trò tố tụng của người này (chỉ để tổ chức và tìm)"
        }
      >
        <option value="">Chưa có vai trò</option>
        {[...ROLE_PRESETS, ...known].map((r) => (
          <option key={r} value={r}>
            {r}
          </option>
        ))}
        <option value={CUSTOM_VALUE}>Vai trò khác…</option>
      </select>
    );
  }
  return (
    <input
      id={id ?? autoId}
      className="field field-sm role-select"
      value={draft}
      autoFocus
      placeholder="Ví dụ: Người bào chữa"
      aria-label="Vai trò khác"
      onChange={(ev) => setDraft(ev.target.value)}
      onBlur={() => {
        // Bỏ trống thì thôi (giữ vai trò cũ); xoá vai trò thì chọn "Chưa có vai trò".
        const v = draft.trim();
        if (v) onChange(v);
        setCustomizing(false);
      }}
      onKeyDown={(ev) => {
        if (ev.key === "Enter") (ev.target as HTMLInputElement).blur();
        if (ev.key === "Escape") {
          ev.stopPropagation();
          setCustomizing(false);
        }
      }}
    />
  );
}
