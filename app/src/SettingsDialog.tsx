// Hộp Cài đặt: cách che Người, Mẫu xuất của Bản đã che, Bảng đối chiếu khi Xuất
// tất cả và engine OCR (chỉ trên macOS). Lưu trên máy (localStorage); mặc định
// Che Tên gọi, Giữ nguyên, không xuất kèm bảng, Tesseract. Chọn Nhãn che cần tự
// nhận diện thì ở popup Đề xuất che.
import {
  type ColorMode,
  type ExportOptions,
  type OcrChoice,
  type OcrEngineInfo,
  type PersonRedaction,
  type TableFormat,
} from "./engine";
import { Dialog } from "./Dialog";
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
  const custom = p.exportChoice.custom;
  const setCustom = (change: Partial<ExportOptions>) =>
    p.onExportChoiceChange({ preset: "custom", custom: { ...custom, ...change } });

  return (
    <Dialog
      title="Cài đặt"
      onClose={p.onClose}
      footer={
        <button className="btn btn-primary" onClick={p.onClose}>
          Xong
        </button>
      }
    >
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
          Cho mọi lần xuất sau khi đổi, cả Xuất tất cả. Vùng che Thực thể luôn tô đặc; Vùng che Con dấu, chữ ký tẩy mực
          đỏ thành màu giấy. Ảnh không bao giờ nét hơn bản scan.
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

    </Dialog>
  );
}
