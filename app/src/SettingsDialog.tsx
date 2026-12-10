// Hộp Cài đặt: các Nhãn che được tự nhận diện (Đề xuất), Tự đề xuất khi
// mở, cách che Người, Mẫu xuất của Bản đã che, Bảng đối chiếu khi Xuất tất cả và
// engine OCR (chỉ trên macOS). Lưu trên máy (localStorage); mặc định Tên người,
// Khu vực và Con dấu, chữ ký, có Tự đề xuất, Che Tên gọi, Giữ nguyên, không xuất
// kèm bảng, Tesseract.
import { useEffect, useRef } from "react";
import { X } from "lucide-react";
import {
  SEAL_LABEL,
  type ColorMode,
  type EntityType,
  type EntityTypeInfo,
  type ExportOptions,
  type OcrChoice,
  type OcrEngineInfo,
  type PersonRedaction,
  type TableFormat,
} from "./engine";
import {
  COLOR_MODES,
  DEFAULT_EXPORT_PRESET,
  DPI_CHOICES,
  EXPORT_CHOICES,
  type ExportChoice,
  JPEG_QUALITIES,
  usesJpeg,
} from "./exportPresets";
import { DEFAULT_PERSON_REDACTION, PERSON_REDACTIONS } from "./personRedaction";
import { TABLE_FORMATS } from "./referenceTable";
import { TYPE_COLOR } from "./entityTypeColors";

const TYPES_KEY = "loai-tu-nhan-dien";
const DEFAULT_TYPES: EntityType[] = ["Person", "Jurisdiction"];
/** Luật nhận diện không Đề xuất Nhãn che này (Khác: người dùng tự đặt khi đánh dấu tay). */
const NEVER_SUGGESTED: EntityType[] = ["Other"];
/** Nhãn che chọn được, theo thứ tự (TYPE_COLOR có đủ mọi Nhãn che: trình biên dịch kiểm tra). */
const SUGGESTABLE = (Object.keys(TYPE_COLOR) as EntityType[]).filter((t) => !NEVER_SUGGESTED.includes(t));
/** Nhãn che cũ đã gộp vào Giấy tờ (Cài đặt lưu từ trước khi gộp). Ngày sinh đã bỏ hẳn. */
const MERGED_INTO_ID_NUMBER = ["Contact", "LicensePlate", "BankAccount"];

export function loadSuggestTypes(): EntityType[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(TYPES_KEY) ?? "null");
    if (Array.isArray(saved)) {
      // Cài đặt lưu từ trước khi gộp Nhãn che: đã bật Liên lạc, Biển số hay Tài
      // khoản thì bật Giấy tờ; tên không còn thì bỏ (engine không nhận).
      const mapped = saved.map((t) => (MERGED_INTO_ID_NUMBER.includes(t) ? "IdNumber" : t));
      return SUGGESTABLE.filter((t) => mapped.includes(t));
    }
  } catch {
    // Giá trị hỏng: dùng mặc định.
  }
  return DEFAULT_TYPES;
}

export function saveSuggestTypes(types: EntityType[]) {
  localStorage.setItem(TYPES_KEY, JSON.stringify(types));
}

const SEALS_KEY = "tu-che-con-dau";

/** Đề xuất con dấu (Con dấu, chữ ký): mặc định bật. */
export function loadSuggestSeals(): boolean {
  return localStorage.getItem(SEALS_KEY) !== "off";
}

export function saveSuggestSeals(on: boolean) {
  localStorage.setItem(SEALS_KEY, on ? "on" : "off");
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
  /** Đề xuất cả con dấu đỏ (Vùng che Con dấu, chữ ký). */
  suggestSeals: boolean;
  onSuggestSealsChange(on: boolean): void;
  /** Tự biến Đề xuất thành Thực thể khi mở Tài liệu (tắt khi đánh dấu Dữ liệu chuẩn). */
  autoSuggest: boolean;
  onAutoSuggestChange(on: boolean): void;
  /** Cách che Người cho Tài liệu mở sau (đổi riêng từng Tài liệu khi Duyệt). */
  personRedaction: PersonRedaction;
  onPersonRedactionChange(style: PersonRedaction): void;
  /** Mẫu xuất cho mọi lần xuất sau (cả Xuất tất cả). */
  exportChoice: ExportChoice;
  onExportChoiceChange(choice: ExportChoice): void;
  /** Định dạng Bảng đối chiếu xuất kèm khi Xuất tất cả; `null`: không kèm. */
  exportAllTableFormat: TableFormat | null;
  onExportAllTableFormatChange(format: TableFormat | null): void;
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
  const custom = p.exportChoice.custom;
  const setCustom = (change: Partial<ExportOptions>) =>
    p.onExportChoiceChange({ preset: "custom", custom: { ...custom, ...change } });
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
          <h3>Tự nhận diện các Nhãn che</h3>
          <p className="hint" style={{ marginBottom: 10 }}>
            Dùng khi mở Tài liệu và khi bấm Đề xuất. Thực thể đã có không đổi; bật thêm Nhãn che rồi bấm Đề xuất để
            nhận diện thêm. Ngày sinh mặc định không che, muốn che thì đánh dấu tay vào Khác.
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
            <label className="check" title="Vệt đỏ hình con dấu trên bản scan màu (không tìm được trên bản xám, đen trắng)">
              <input type="checkbox" checked={p.suggestSeals} onChange={(e) => p.onSuggestSealsChange(e.target.checked)} />
              {SEAL_LABEL}
            </label>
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

        <section className="dialog-section">
          <h3>Bản đã che</h3>
          <p className="hint" style={{ marginBottom: 10 }}>
            Cho mọi lần xuất sau khi đổi, cả Xuất tất cả. Vùng che luôn tô đặc; ảnh không bao giờ nét hơn bản scan.
          </p>
          <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
            {EXPORT_CHOICES.map((o) => (
              <label key={o.id} className="check">
                <input
                  type="radio"
                  name="mau-xuat"
                  checked={p.exportChoice.preset === o.id}
                  onChange={() => p.onExportChoiceChange({ ...p.exportChoice, preset: o.id })}
                />
                <span style={{ whiteSpace: "nowrap" }}>{o.name}</span>
                <span className="hint">{o.hint}</span>
                {o.id === DEFAULT_EXPORT_PRESET && <span className="badge">Mặc định</span>}
              </label>
            ))}
          </div>
          {p.exportChoice.preset === "custom" && (
            <div className="form-grid export-custom">
              <label htmlFor="xuat-mau">Màu</label>
              <select
                id="xuat-mau"
                className="field"
                value={custom.color}
                onChange={(e) => setCustom({ color: e.target.value as ColorMode })}
              >
                {COLOR_MODES.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
              </select>
              <label htmlFor="xuat-dpi">Độ phân giải</label>
              <select
                id="xuat-dpi"
                className="field"
                value={custom.max_dpi ?? "goc"}
                onChange={(e) => setCustom({ max_dpi: e.target.value === "goc" ? null : Number(e.target.value) })}
              >
                {DPI_CHOICES.map((d) => (
                  <option key={d ?? "goc"} value={d ?? "goc"}>
                    {d === null ? "Gốc (như bản scan)" : `${d} dpi`}
                  </option>
                ))}
              </select>
              <label htmlFor="xuat-jpeg">Chất lượng</label>
              <select
                id="xuat-jpeg"
                className="field"
                value={custom.jpeg_quality}
                disabled={!usesJpeg(custom.color)}
                title={usesJpeg(custom.color) ? undefined : "Đen trắng không dùng JPEG"}
                onChange={(e) => setCustom({ jpeg_quality: Number(e.target.value) })}
              >
                {JPEG_QUALITIES.map((q) => (
                  <option key={q} value={q}>
                    JPEG {q}
                  </option>
                ))}
              </select>
            </div>
          )}
        </section>

        <section className="dialog-section">
          <h3>Xuất tất cả kèm Bảng đối chiếu</h3>
          <p className="hint" style={{ marginBottom: 10 }}>
            Ghi thêm Bảng đối chiếu (Tên nhãn và Giá trị gốc) cạnh mỗi Bản đã che. File này chứa Giá trị gốc: chỉ bật khi
            cần, và giữ kín như hồ sơ gốc. Xuất bảng của một Tài liệu thì dùng menu ⋯.
          </p>
          <div style={{ display: "flex", gap: 14, flexWrap: "wrap" }}>
            <label className="check">
              <input
                type="radio"
                name="bang-doi-chieu"
                checked={p.exportAllTableFormat === null}
                onChange={() => p.onExportAllTableFormatChange(null)}
              />
              Không
              <span className="badge">Mặc định</span>
            </label>
            {TABLE_FORMATS.map((f) => (
              <label key={f.id} className="check" title={f.hint}>
                <input
                  type="radio"
                  name="bang-doi-chieu"
                  checked={p.exportAllTableFormat === f.id}
                  onChange={() => p.onExportAllTableFormatChange(f.id)}
                />
                {f.name}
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
