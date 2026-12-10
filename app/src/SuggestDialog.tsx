// Popup Đề xuất che: chọn các Nhãn che cần tự nhận diện (và con dấu) rồi bắt
// đầu che. Nhớ lựa chọn lần trước trên máy (localStorage), dùng chung cho mọi
// Tài liệu; lần đầu chọn sẵn Tên người, Khu vực và Con dấu, chữ ký.
import { useState } from "react";
import { SEAL_LABEL, type EntityType, type EntityTypeInfo } from "./engine";
import { Dialog } from "./Dialog";
import { TYPE_COLOR } from "./entityTypeColors";

const TYPES_KEY = "loai-tu-nhan-dien";
const DEFAULT_TYPES: EntityType[] = ["Person", "Jurisdiction"];
/** Luật nhận diện không Đề xuất Nhãn che này (Khác: người dùng tự đặt khi đánh dấu tay). */
const NEVER_SUGGESTED: EntityType[] = ["Other"];
/** Nhãn che chọn được, theo thứ tự (TYPE_COLOR có đủ mọi Nhãn che: trình biên dịch kiểm tra). */
const SUGGESTABLE = (Object.keys(TYPE_COLOR) as EntityType[]).filter((t) => !NEVER_SUGGESTED.includes(t));
/** Nhãn che cũ đã gộp vào Giấy tờ (lựa chọn lưu từ trước khi gộp). Ngày sinh đã bỏ hẳn. */
const MERGED_INTO_ID_NUMBER = ["Contact", "LicensePlate", "BankAccount"];

function loadSuggestTypes(): EntityType[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(TYPES_KEY) ?? "null");
    if (Array.isArray(saved)) {
      // Lưu từ trước khi gộp Nhãn che: đã bật Liên lạc, Biển số hay Tài khoản
      // thì bật Giấy tờ; tên không còn thì bỏ (engine không nhận).
      const mapped = saved.map((t) => (MERGED_INTO_ID_NUMBER.includes(t) ? "IdNumber" : t));
      return SUGGESTABLE.filter((t) => mapped.includes(t));
    }
  } catch {
    // Giá trị hỏng: dùng mặc định.
  }
  return DEFAULT_TYPES;
}

const SEALS_KEY = "tu-che-con-dau";

/** Đề xuất con dấu (Con dấu, chữ ký): mặc định chọn. */
const loadSuggestSeals = () => localStorage.getItem(SEALS_KEY) !== "off";

/** Nhớ lựa chọn cho lần Đề xuất che sau, ở mọi Tài liệu. */
function saveSuggestChoice(types: EntityType[], seals: boolean) {
  localStorage.setItem(TYPES_KEY, JSON.stringify(types));
  localStorage.setItem(SEALS_KEY, seals ? "on" : "off");
}

interface Props {
  entityTypes: EntityTypeInfo[];
  /** OCR thất bại: chỉ Đề xuất con dấu được (tìm trên ảnh trang, không cần chữ). */
  ocrFailed: boolean;
  onStart(types: EntityType[], seals: boolean): void;
  onClose(): void;
}

export function SuggestDialog(p: Props) {
  const [types, setTypes] = useState(loadSuggestTypes);
  const [seals, setSeals] = useState(loadSuggestSeals);
  const chosenTypes = p.ocrFailed ? [] : types;
  const nothingChosen = chosenTypes.length === 0 && !seals;

  const toggle = (id: EntityType, on: boolean) => setTypes((t) => (on ? [...t, id] : t.filter((x) => x !== id)));

  function start() {
    saveSuggestChoice(types, seals);
    p.onStart(chosenTypes, seals);
  }

  return (
    <Dialog
      title="Đề xuất che"
      onClose={p.onClose}
      footer={
        <>
          <button className="btn btn-ghost" onClick={p.onClose}>
            Huỷ
          </button>
          <button className="btn btn-primary" onClick={start} disabled={nothingChosen}>
            Bắt đầu che
          </button>
        </>
      }
    >
      <section className="dialog-section">
        <p className="hint" style={{ marginBottom: 10 }}>
          Tự nhận diện các Nhãn che đã chọn và che ngay; hãy soát lại sau đó. Thực thể đã có giữ nguyên, chỗ đã bỏ không
          che lại. Ngày sinh mặc định không che, muốn che thì đánh dấu tay vào Khác.
        </p>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: "6px 12px" }}>
          {p.entityTypes
            .filter((t) => SUGGESTABLE.includes(t.id))
            .map((t) => (
              <label key={t.id} className={`check${p.ocrFailed ? " faint" : ""}`}>
                <input
                  type="checkbox"
                  checked={!p.ocrFailed && types.includes(t.id)}
                  disabled={p.ocrFailed}
                  onChange={(e) => toggle(t.id, e.target.checked)}
                />
                {t.name}
                {p.ocrFailed && <span className="hint">cần OCR</span>}
              </label>
            ))}
          <label className="check" title="Vệt đỏ hình con dấu trên bản scan màu (không tìm được trên bản xám, đen trắng)">
            <input type="checkbox" checked={seals} onChange={(e) => setSeals(e.target.checked)} />
            {SEAL_LABEL}
          </label>
        </div>
      </section>
    </Dialog>
  );
}
