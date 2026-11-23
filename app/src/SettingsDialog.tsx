// Hộp Cài đặt: các Loại thực thể được tự nhận diện (Đề xuất), Tự đề xuất khi
// mở, cách che Người và engine OCR (chỉ trên macOS). Lưu trên máy
// (localStorage); mặc định Người và Khu vực, có Tự đề xuất, Che Tên gọi, Tesseract.
import { useEffect, useRef } from "react";
import { X } from "lucide-react";
import type { EntityType, EntityTypeInfo, OcrChoice, OcrEngineInfo, PersonRedaction } from "./engine";
import { DEFAULT_PERSON_REDACTION, PERSON_REDACTIONS } from "./personRedaction";

const TYPES_KEY = "loai-tu-nhan-dien";
const DEFAULT_TYPES: EntityType[] = ["Person", "Jurisdiction"];
/** Luật nhận diện không Đề xuất Loại này (muốn che thì đánh dấu tay). */
const NEVER_SUGGESTED: EntityType[] = ["BirthDate"];

export function loadSuggestTypes(): EntityType[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(TYPES_KEY) ?? "null");
    if (Array.isArray(saved)) return saved as EntityType[];
  } catch {
    // Giá trị hỏng: dùng mặc định.
  }
  return DEFAULT_TYPES;
}

export function saveSuggestTypes(types: EntityType[]) {
  localStorage.setItem(TYPES_KEY, JSON.stringify(types));
}

const OCR_KEY = "engine-ocr";

export function loadOcrEngine(): OcrChoice {
  return localStorage.getItem(OCR_KEY) === "AppleVision" ? "AppleVision" : "Tesseract";
}

export function saveOcrEngine(engine: OcrChoice) {
  localStorage.setItem(OCR_KEY, engine);
}

/**
 * Engine sẽ dùng: engine đã chọn, hoặc Tesseract khi máy này không dùng được nó.
 * Danh sách engine chưa tải xong thì theo lựa chọn đã lưu (không dùng được thì
 * OCR báo lỗi rõ ràng).
 */
export function usableOcrEngine(chosen: OcrChoice, engines: OcrEngineInfo[]): OcrChoice {
  const info = engines.find((e) => e.id === chosen);
  return engines.length === 0 || info?.unavailable === null ? chosen : "Tesseract";
}

interface Props {
  entityTypes: EntityTypeInfo[];
  suggestTypes: EntityType[];
  onChange(types: EntityType[]): void;
  /** Tự biến Đề xuất thành Thực thể khi mở Tài liệu (tắt khi đánh dấu Dữ liệu chuẩn). */
  autoSuggest: boolean;
  onAutoSuggestChange(on: boolean): void;
  /** Cách che Người cho Tài liệu mở sau (đổi riêng từng Tài liệu khi Duyệt). */
  personRedaction: PersonRedaction;
  onPersonRedactionChange(style: PersonRedaction): void;
  /** Các engine OCR của máy này; chỉ một engine thì không hiện lựa chọn. */
  ocrEngines: OcrEngineInfo[];
  /** Engine đang dùng (đã tính trường hợp engine đã chọn không dùng được). */
  ocrEngine: OcrChoice;
  onOcrEngineChange(engine: OcrChoice): void;
  onClose(): void;
}

export function SettingsDialog(p: Props) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && p.onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [p]);

  // Mở hộp thoại: đưa con trỏ bàn phím vào trong; đóng: trả về chỗ cũ.
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    ref.current?.querySelector<HTMLElement>("button")?.focus();
    return () => previous?.focus();
  }, []);

  /** Tab, Shift+Tab đi vòng trong hộp thoại, không ra Tài liệu phía sau. */
  function trapFocus(e: React.KeyboardEvent) {
    if (e.key !== "Tab" || !ref.current) return;
    const items = [...ref.current.querySelectorAll<HTMLElement>("button, input, select")].filter((el) => !el.matches(":disabled"));
    const [first, last] = [items[0], items[items.length - 1]];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }

  const choosable = p.entityTypes.filter((t) => !NEVER_SUGGESTED.includes(t.id));
  const toggle = (id: EntityType, on: boolean) =>
    p.onChange(on ? [...p.suggestTypes, id] : p.suggestTypes.filter((x) => x !== id));

  return (
    <div className="overlay" onClick={p.onClose}>
      <div
        className="dialog"
        ref={ref}
        role="dialog"
        aria-modal="true"
        aria-label="Cài đặt"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={trapFocus}
      >
        <div className="dialog-header">
          <h2>Cài đặt</h2>
          <button className="btn btn-ghost btn-icon" onClick={p.onClose} aria-label="Đóng">
            <X size={18} />
          </button>
        </div>

        <section className="dialog-section">
          <h3>Tự nhận diện các Loại thực thể</h3>
          <p className="hint" style={{ marginBottom: 10 }}>
            Dùng khi mở Tài liệu và khi bấm Đề xuất. Thực thể đã có không đổi; bật thêm Loại rồi bấm Đề xuất để nhận
            diện thêm. Ngày sinh không tự nhận diện, muốn che thì đánh dấu tay.
          </p>
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: "6px 12px" }}>
            {choosable.map((t) => (
              <label key={t.id} className="check">
                <input
                  type="checkbox"
                  checked={p.suggestTypes.includes(t.id)}
                  onChange={(e) => toggle(t.id, e.target.checked)}
                />
                {t.name}
              </label>
            ))}
          </div>
        </section>

        <section className="dialog-section">
          <label className="switch" style={{ justifyContent: "space-between", width: "100%" }}>
            <span>
              <h3>Tự đề xuất khi mở</h3>
              <span className="hint">Tắt khi đánh dấu Dữ liệu chuẩn, để không bắt đầu từ chính kết quả cần đo.</span>
            </span>
            <input type="checkbox" checked={p.autoSuggest} onChange={(e) => p.onAutoSuggestChange(e.target.checked)} />
          </label>
        </section>

        <section className="dialog-section">
          <h3>Cách che Người</h3>
          <p className="hint" style={{ marginBottom: 10 }}>
            Cho Tài liệu mở sau khi đổi; đổi riêng từng Tài liệu ở cột Thực thể.
          </p>
          <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
            {PERSON_REDACTIONS.map((o) => (
              <label key={o.id} className="check">
                <input
                  type="radio"
                  name="cach-che-nguoi"
                  checked={p.personRedaction === o.id}
                  onChange={() => p.onPersonRedactionChange(o.id)}
                />
                {o.title}
                <span className="hint">{o.example}</span>
                {o.id === DEFAULT_PERSON_REDACTION && <span className="badge">Mặc định</span>}
              </label>
            ))}
          </div>
        </section>

        {p.ocrEngines.length > 1 && (
          <section className="dialog-section">
            <h3>Engine OCR</h3>
            <p className="hint" style={{ marginBottom: 10 }}>
              Áp dụng cho Tài liệu mở sau khi đổi. Apple Vision nhanh hơn khoảng 4 lần, độ phủ gần như Tesseract, nhưng
              Vùng che rộng hơn chữ (có thể lấn lên dấu của dòng bên dưới).
            </p>
            <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
              {p.ocrEngines.map((e) => (
                <label key={e.id} className={`check${e.unavailable ? " faint" : ""}`} title={e.unavailable ?? undefined}>
                  <input
                    type="radio"
                    name="engine-ocr"
                    checked={p.ocrEngine === e.id}
                    disabled={e.unavailable !== null}
                    onChange={() => p.onOcrEngineChange(e.id)}
                  />
                  {e.name}
                  {e.id === "Tesseract" && <span className="badge">Mặc định</span>}
                  {e.unavailable && <span className="hint">không dùng được: {e.unavailable}</span>}
                </label>
              ))}
            </div>
          </section>
        )}

        <div className="dialog-footer">
          <button className="btn btn-primary" onClick={p.onClose}>
            Xong
          </button>
        </div>
      </div>
    </div>
  );
}
