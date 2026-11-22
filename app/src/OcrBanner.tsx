// Thanh báo trạng thái OCR ngay trên trang: đang chờ trong hàng đợi, đang chạy
// (tiến độ, thời gian còn lại, việc gì phải chờ), thất bại, hoặc vừa xong (tự
// ẩn sau vài giây).
import { useEffect, useRef, useState } from "react";
import { CircleCheck, CircleX, Clock, LoaderCircle, X } from "lucide-react";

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
      <div className="banner" role="status" style={{ background: "var(--surface-muted)", color: "var(--text-muted)" }}>
        <Clock size={16} />
        <div className="banner-body">
          <strong>Đang chờ OCR{position > 0 ? `: thứ ${position} trong hàng` : "…"}</strong>
          <div className="banner-sub">Tài liệu khác đang được OCR; tab này tự chạy khi tới lượt. Trong lúc chờ vẫn xem và lật trang được.</div>
        </div>
      </div>
    );
  }
  if (p.ocr.state === "running") {
    const { done, total } = p.ocr;
    const ocrDone = done >= total;
    return (
      <div className="banner banner-info" role="status">
        <LoaderCircle size={16} className="spin" />
        <div className="banner-body">
          <strong>
            {ocrDone
              ? p.withSuggestions
                ? "OCR xong, đang Đề xuất và Lan truyền…"
                : "OCR xong, đang hoàn tất…"
              : `Đang nhận dạng chữ (OCR): ${done}/${total} trang`}
          </strong>
          <div className="banner-sub">
            Trong lúc chờ vẫn xem, lật trang và vẽ Vùng che được. Bôi đen chữ, tìm, Đề xuất và xuất dùng được khi OCR xong.
          </div>
        </div>
        {!ocrDone && <span className="banner-sub">{remaining(p.startedAt, done, total)}</span>}
        <progress value={done} max={Math.max(total, 1)} />
      </div>
    );
  }
  if (p.ocr.state === "failed") {
    return (
      <div className="banner banner-danger" role="alert">
        <CircleX size={16} />
        <div className="banner-body">
          <strong>OCR thất bại:</strong> {p.ocr.error}
          <div className="banner-sub">Vẫn vẽ Vùng che bằng tay và xuất được, nhưng Bản đã che sẽ không có lớp chữ.</div>
        </div>
      </div>
    );
  }
  if (finished) {
    return (
      <div className="banner banner-success" role="status">
        <CircleCheck size={16} />
        <span className="banner-body">
          <strong>Đã OCR xong {p.pages} trang.</strong>{" "}
          {p.withSuggestions
            ? `Đề xuất đã thêm ${p.entities} Thực thể, hãy soát lại trong danh sách bên phải.`
            : "Bôi đen chữ hoặc tìm để che; bấm Đề xuất để nhận diện tự động."}
        </span>
        <button className="btn btn-ghost btn-icon btn-sm" onClick={() => setFinished(false)} aria-label="Đóng thông báo">
          <X size={14} />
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

