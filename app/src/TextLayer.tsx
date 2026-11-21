// Lớp chữ OCR trong suốt đặt trên ảnh trang: bôi đen chữ bằng chuột như trong
// trình đọc PDF. Thả chuột sau khi bôi đen thì báo đoạn chữ đã chọn; bấm (không
// kéo) thì báo vị trí bấm để chọn Vùng che hoặc Lần nhắc ở đó.
import { useEffect, useMemo, useRef } from "react";
import type { WordView } from "./engine";

export interface TextSelection {
  /** Đoạn ký tự (theo ký tự Unicode) trong từng từ OCR, theo thứ tự đọc. */
  spans: { word: number; start: number; end: number }[];
  /** Chữ đã chọn, các từ cách nhau một dấu cách. */
  text: string;
}

interface Props {
  words: WordView[];
  /** Số pixel màn hình trên một điểm PDF. */
  scale: number;
  width: number;
  height: number;
  /** Đang giữ Shift: nhường chuột cho việc vẽ, sửa Vùng che. */
  passThrough: boolean;
  onSelect(sel: TextSelection, at: { x: number; y: number }): void;
  /** Bấm không kéo, toạ độ tính bằng điểm PDF. */
  onClick(pt: { x: number; y: number }): void;
}

const FONT = "sans-serif";

export function TextLayer(p: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const measure = useMemo(() => document.createElement("canvas").getContext("2d")!, []);
  /** Lần kéo hiện tại bắt đầu trên lớp chữ (thả chuột có thể ở ngoài trang). */
  const dragging = useRef(false);
  const latest = useRef(p);
  latest.current = p;

  useEffect(() => {
    const up = (e: MouseEvent) => {
      if (!dragging.current) return;
      dragging.current = false;
      finish(e, latest.current);
    };
    window.addEventListener("mouseup", up);
    return () => window.removeEventListener("mouseup", up);
    // Đăng ký một lần; `finish` đọc props mới nhất qua `latest`.
  }, []);

  function finish(e: MouseEvent, p: Props) {
    const sel = window.getSelection();
    const box = ref.current!.getBoundingClientRect();
    if (!sel || sel.isCollapsed || sel.rangeCount === 0) {
      p.onClick({ x: (e.clientX - box.left) / p.scale, y: (e.clientY - box.top) / p.scale });
      return;
    }
    const range = sel.getRangeAt(0);
    const spans: TextSelection["spans"] = [];
    const parts: string[] = [];
    for (const el of ref.current!.querySelectorAll<HTMLSpanElement>("span[data-w]")) {
      if (!range.intersectsNode(el)) continue;
      const text = el.textContent ?? "";
      const node = el.firstChild;
      // Chuyển vị trí UTF-16 của DOM sang vị trí ký tự Unicode như engine dùng.
      const chars = (utf16: number) => Array.from(text.slice(0, utf16)).length;
      const start = node && range.startContainer === node ? chars(range.startOffset) : 0;
      const end = node && range.endContainer === node ? chars(range.endOffset) : Array.from(text).length;
      if (end <= start) continue;
      spans.push({ word: Number(el.dataset.w), start, end });
      parts.push(Array.from(text).slice(start, end).join(""));
    }
    if (spans.length > 0) p.onSelect({ spans, text: parts.join(" ") }, { x: e.clientX, y: e.clientY });
  }

  return (
    <div
      ref={ref}
      className="text-layer"
      onMouseDown={() => (dragging.current = true)}
      style={{
        position: "absolute",
        inset: 0,
        width: p.width,
        height: p.height,
        pointerEvents: p.passThrough ? "none" : "auto",
        cursor: "text",
      }}
    >
      {p.words.map((w) => {
        const s = p.scale;
        const size = Math.max(w.bbox.height * s * 0.9, 1);
        measure.font = `${size}px ${FONT}`;
        const natural = measure.measureText(w.text).width || 1;
        return (
          <span
            key={w.index}
            data-w={w.index}
            style={{
              position: "absolute",
              left: w.bbox.x * s,
              top: w.bbox.y * s,
              fontSize: size,
              fontFamily: FONT,
              lineHeight: 1,
              whiteSpace: "pre",
              transformOrigin: "0 0",
              transform: `scaleX(${(w.bbox.width * s) / natural})`,
            }}
          >
            {w.text}
          </span>
        );
      })}
    </div>
  );
}
