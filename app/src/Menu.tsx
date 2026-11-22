// Menu thả xuống gắn với một nút: bấm ra ngoài, Esc hoặc chọn một mục thì đóng.
import { useEffect, useRef, useState, type ReactNode } from "react";

interface Props {
  /** Nội dung nút mở menu (thường là một icon). */
  trigger: ReactNode;
  label: string;
  title?: string;
  /** Các mục; `close()` đóng menu (gọi sau khi chọn). */
  children(close: () => void): ReactNode;
}

export function Menu(p: Props) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => !ref.current?.contains(e.target as Node) && setOpen(false);
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("mousedown", onDown);
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("keydown", onKey);
    };
  }, [open]);

  return (
    <div className="menu-anchor" ref={ref}>
      <button
        className="btn btn-ghost btn-icon"
        aria-label={p.label}
        aria-haspopup="menu"
        aria-expanded={open}
        title={p.title ?? p.label}
        onClick={() => setOpen((o) => !o)}
      >
        {p.trigger}
      </button>
      {open && (
        <div className="menu" role="menu">
          {p.children(() => setOpen(false))}
        </div>
      )}
    </div>
  );
}
