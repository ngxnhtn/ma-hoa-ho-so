// Khung hộp thoại dùng chung: lớp phủ (bấm ra ngoài hay Esc thì đóng), tiêu đề
// có nút đóng, nội dung, và các nút ở chân. Mở thì đưa con trỏ bàn phím vào
// trong, Tab đi vòng trong hộp; đóng thì trả con trỏ về chỗ cũ.
import { useEffect, useRef, type ReactNode } from "react";
import { X } from "lucide-react";

interface Props {
  title: string;
  onClose(): void;
  children: ReactNode;
  /** Các nút ở chân hộp thoại; bỏ trống khi nội dung đã có nút riêng. */
  footer?: ReactNode;
  /** Lớp thêm cho hộp thoại (ví dụ hộp rộng hơn). */
  className?: string;
}

export function Dialog(p: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const onCloseRef = useRef(p.onClose);
  onCloseRef.current = p.onClose;

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && onCloseRef.current();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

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

  return (
    <div className="overlay" onClick={p.onClose}>
      <div
        className={`dialog${p.className ? ` ${p.className}` : ""}`}
        ref={ref}
        role="dialog"
        aria-modal="true"
        aria-label={p.title}
        onClick={(e) => e.stopPropagation()}
        onKeyDown={trapFocus}
      >
        <div className="dialog-header">
          <h2>{p.title}</h2>
          <button className="btn btn-ghost btn-icon" onClick={p.onClose} aria-label="Đóng">
            <X size={18} />
          </button>
        </div>
        {p.children}
        {p.footer && <div className="dialog-footer">{p.footer}</div>}
      </div>
    </div>
  );
}
