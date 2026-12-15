// Người chờ: ghi tên + vai trò trước, thêm Tài liệu (hay OCR xong) nhắc tới
// thì tự nở thành Thực thể. Danh sách chờ hiện riêng, không phải Thực thể.
import { useId, useState } from "react";
import { Plus, X } from "lucide-react";
import { RoleSelect } from "./RoleSelect";
import type { WantedPersonView } from "./engine";

export function WantedList({
  wanted,
  onAdd,
  onRemove,
}: {
  wanted: WantedPersonView[];
  onAdd(name: string, role: string | null): void;
  onRemove(name: string): void;
}) {
  const [name, setName] = useState("");
  const [role, setRole] = useState<string | null>(null);
  const [error, setError] = useState("");
  const nameId = useId();

  function add() {
    const v = name.trim();
    if (!v) {
      setError("Gõ tên người cần chờ.");
      return;
    }
    if (wanted.some((w) => w.name === v)) {
      setError(`Đã có "${v}" trong danh sách chờ.`);
      return;
    }
    setError("");
    onAdd(v, role);
    setName("");
    setRole(null);
  }

  return (
    <div className="wanted">
      <div className="wanted-form">
        <label htmlFor={nameId} className="wanted-label">
          Ghi tên người trước, thêm Tài liệu sau
        </label>
        <div className="wanted-inputs">
          <input
            id={nameId}
            className="field"
            value={name}
            placeholder="Ví dụ: Nguyễn Văn An"
            autoComplete="off"
            onChange={(ev) => {
              setName(ev.target.value);
              setError("");
            }}
            onKeyDown={(ev) => {
              if (ev.key === "Enter") add();
            }}
          />
          <RoleSelect value={role} onChange={setRole} />
          <button className="btn btn-primary btn-sm" onClick={add} title="Ghi tên để chờ (thêm Tài liệu nhắc tới thì tự che)">
            <Plus size={14} />
            Ghi chờ
          </button>
        </div>
        {error && (
          <p className="error-text" role="alert">
            {error}
          </p>
        )}
      </div>
      {wanted.length > 0 && (
        <ul className="wanted-list" aria-label="Người đang chờ">
          {wanted.map((w) => (
            <li key={w.name} className="wanted-item">
              <span className="wanted-name">{w.name}</span>
              {w.role && <span className="wanted-role">{w.role}</span>}
              <span className="hint">Chưa thấy trong Tài liệu nào</span>
              <button
                className="btn btn-ghost btn-icon btn-sm"
                onClick={() => onRemove(w.name)}
                title={`Bỏ chờ "${w.name}" (Hoàn tác được)`}
                aria-label={`Bỏ chờ ${w.name}`}
              >
                <X size={14} />
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
