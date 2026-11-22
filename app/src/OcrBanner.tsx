// Thanh báo trạng thái OCR ngay trên trang: đang chờ trong hàng đợi, đang chạy
// (tiến độ, thời gian còn lại, việc gì phải chờ), thất bại, hoặc vừa xong (tự
// ẩn sau vài giây).
import { useEffect, useRef, useState } from "react";

export type Ocr =
  | { state: "idle" }
  /** `position`: thứ tự trong hàng chờ (từ 1); 0 khi chưa biết. */
  | { state: "queued"; position: number }
  | { state: "running"; done: number; total: number }
  | { state: "done" }
  | { state: "failed"; error: string };

/** OCR đã kết thúc (xong hoặc thất bại): không còn chờ hay chạy. */
export const ocrFinished = (ocr: Ocr | undefined) => ocr?.state === "done" || ocr?.state === "failed";

interface Props {
  ocr: Ocr;
  pages: number;
  /** Lúc bắt đầu OCR (`Date.now()`), để ước thời gian còn lại. */
  startedAt: number;
  /** Tài liệu mở với "Tự đề xuất khi mở": Đề xuất chạy ngay sau OCR. */
  withSuggestions: boolean;
  /** Số Thực thể hiện có (sau Đề xuất). */
  entities: number;
}

const FINISHED_FOR_MS = 8000;

export function OcrBanner(p: Props) {
  const [finished, setFinished] = useState(false);
  const wasRunning = useRef(false);

  useEffect(() => {
    if (p.ocr.state === "running") {
      wasRunning.current = true;
      setFinished(false);
      return;
    }
    if (p.ocr.state !== "done" || !wasRunning.current) return;
    wasRunning.current = false;
    setFinished(true);
    const t = setTimeout(() => setFinished(false), FINISHED_FOR_MS);
    return () => clearTimeout(t);
  }, [p.ocr.state]);

  if (p.ocr.state === "queued") {
    const { position } = p.ocr;
    return (
      <div style={{ ...bar, background: "#f8fafc", borderColor: "#e2e8f0", color: "#334155" }}>
        <strong>⏳ Đang chờ OCR{position > 0 ? `: thứ ${position} trong hàng` : "…"}</strong>
        <div style={{ fontSize: 12, marginTop: 2 }}>
          Tài liệu khác đang được OCR; tab này tự chạy khi tới lượt. Trong lúc chờ vẫn xem và lật trang được.
        </div>
      </div>
    );
  }
  if (p.ocr.state === "running") {
    const { done, total } = p.ocr;
    const ocrDone = done >= total;
    return (
      <div style={{ ...bar, background: "#eff6ff", borderColor: "#bfdbfe", color: "#1e3a8a" }}>
        <div style={{ display: "flex", gap: 10, alignItems: "center" }}>
          <span className="spinner" />
          <strong>
            {ocrDone
              ? p.withSuggestions
                ? "OCR xong, đang Đề xuất và Lan truyền…"
                : "OCR xong, đang hoàn tất…"
              : `Đang nhận dạng chữ (OCR): ${done}/${total} trang`}
          </strong>
          <progress value={done} max={Math.max(total, 1)} style={{ flex: 1, maxWidth: 360 }} />
          {!ocrDone && <span>{remaining(p.startedAt, done, total)}</span>}
        </div>
        <div style={{ fontSize: 12, marginTop: 2 }}>
          Trong lúc chờ vẫn xem và lật trang được. Bôi đen chữ, tìm, Đề xuất và xuất Bản đã che sẽ dùng được khi OCR
          xong.
        </div>
      </div>
    );
  }
  if (p.ocr.state === "failed") {
    return (
      <div style={{ ...bar, background: "#fef2f2", borderColor: "#fecaca", color: "#991b1b" }}>
        <strong>OCR thất bại:</strong> {p.ocr.error}. Vẫn che tay và xuất được, nhưng Bản đã che sẽ không có lớp chữ.
      </div>
    );
  }
  if (finished) {
    return (
      <div style={{ ...bar, background: "#f0fdf4", borderColor: "#bbf7d0", color: "#166534", display: "flex", gap: 8 }}>
        <span style={{ flex: 1 }}>
          <strong>✓ Đã OCR xong {p.pages} trang.</strong>{" "}
          {p.withSuggestions
            ? `Đề xuất đã thêm ${p.entities} Thực thể, hãy soát lại trong danh sách bên phải.`
            : "Bôi đen chữ hoặc tìm để che; bấm Đề xuất để nhận diện tự động."}
        </span>
        <button onClick={() => setFinished(false)} title="Đóng" style={{ border: "none", background: "none" }}>
          ×
        </button>
      </div>
    );
  }
  return null;
}

/** Ước thời gian còn lại theo tốc độ các trang đã xong. */
function remaining(startedAt: number, done: number, total: number): string {
  if (done === 0) return "đang bắt đầu…";
  const ms = ((Date.now() - startedAt) / done) * (total - done);
  const minutes = Math.ceil(ms / 60000);
  return minutes <= 1 ? "còn dưới 1 phút" : `còn khoảng ${minutes} phút`;
}

const bar: React.CSSProperties = { padding: "8px 12px", borderBottom: "1px solid", fontSize: 14 };
