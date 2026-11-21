// Một trang của Tài liệu với các Vùng che: kéo trên vùng trống để vẽ,
// bấm để chọn, kéo/kéo góc để sửa, Delete/Backspace để xoá.
import { useEffect, useRef, useState } from "react";
import { Image as KImage, Layer, Rect, Stage, Transformer } from "react-konva";
import type Konva from "konva";
import type { PageInfo, Rect as PtRect, RedactionRegion } from "./engine";

/** Vùng che trên màn hình Duyệt: thêm `id` để chọn và sửa. */
export interface EditableRegion extends RedactionRegion {
  id: string;
}

interface Props {
  page: number;
  info: PageInfo;
  /** `null` khi ảnh trang đang được dựng: chưa cho vẽ để tránh che theo ảnh của trang khác. */
  imageUrl: string | null;
  /** Số pixel màn hình trên một điểm PDF. */
  scale: number;
  regions: EditableRegion[];
  selectedId: string | null;
  onSelect(id: string | null): void;
  onAdd(r: EditableRegion): void;
  onChange(r: EditableRegion): void;
}

const MIN_SIZE_PT = 3;

interface Draft {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

export function PageCanvas(p: Props) {
  const image = useImage(p.imageUrl);
  const stageRef = useRef<Konva.Stage>(null);
  const trRef = useRef<Konva.Transformer>(null);
  const shapeRefs = useRef(new Map<string, Konva.Rect>());
  const [draft, setDraft] = useState<Draft | null>(null);
  const s = p.scale;

  useEffect(() => {
    const node = p.selectedId ? shapeRefs.current.get(p.selectedId) : undefined;
    trRef.current?.nodes(node ? [node] : []);
  }, [p.selectedId, p.regions]);

  // Thả chuột ở bất kỳ đâu (kể cả ngoài trang) đều kết thúc Vùng che đang vẽ.
  useEffect(() => {
    if (!draft) return;
    const finish = () => {
      setDraft(null);
      const r = normalize(draft, p.info);
      if (r.width >= MIN_SIZE_PT && r.height >= MIN_SIZE_PT) {
        const region = { id: crypto.randomUUID(), page: p.page, ...r };
        p.onAdd(region);
        p.onSelect(region.id);
      }
    };
    window.addEventListener("mouseup", finish);
    return () => window.removeEventListener("mouseup", finish);
  }, [draft, p]);

  const pointerPt = () => {
    const pos = stageRef.current!.getPointerPosition()!;
    return { x: pos.x / s, y: pos.y / s };
  };

  return (
    <Stage
      ref={stageRef}
      width={p.info.width_pt * s}
      height={p.info.height_pt * s}
      onMouseDown={(e) => {
        if (!image) return;
        if (e.target !== e.target.getStage() && e.target.name() !== "page") return;
        p.onSelect(null);
        const { x, y } = pointerPt();
        setDraft({ x0: x, y0: y, x1: x, y1: y });
      }}
      onMouseMove={() => {
        if (!draft) return;
        const { x, y } = pointerPt();
        setDraft({ ...draft, x1: x, y1: y });
      }}
      style={{ cursor: image ? "crosshair" : "wait", boxShadow: "0 1px 6px rgba(0,0,0,.3)", background: "white" }}
    >
      <Layer>
        {image && <KImage name="page" image={image} width={p.info.width_pt * s} height={p.info.height_pt * s} />}
        {p.regions.map((r) => (
          <Rect
            key={r.id}
            ref={(node) => {
              if (node) shapeRefs.current.set(r.id, node);
              else shapeRefs.current.delete(r.id);
            }}
            {...toScreen(r, s)}
            fill="rgba(0,0,0,0.6)"
            stroke={r.id === p.selectedId ? "#e11d48" : "black"}
            strokeWidth={1}
            draggable
            onMouseDown={(e) => {
              e.cancelBubble = true;
              p.onSelect(r.id);
            }}
            onDragEnd={(e) => p.onChange({ ...r, x: e.target.x() / s, y: e.target.y() / s })}
            onTransformEnd={(e) => {
              const n = e.target;
              const next = {
                ...r,
                x: n.x() / s,
                y: n.y() / s,
                width: (n.width() * n.scaleX()) / s,
                height: (n.height() * n.scaleY()) / s,
              };
              n.scaleX(1);
              n.scaleY(1);
              p.onChange(next);
            }}
          />
        ))}
        {draft && <Rect {...toScreen(normalize(draft, p.info), s)} fill="rgba(0,0,0,0.4)" stroke="#e11d48" dash={[4, 3]} />}
        <Transformer
          ref={trRef}
          rotateEnabled={false}
          keepRatio={false}
          flipEnabled={false}
          boundBoxFunc={(oldBox, newBox) =>
            newBox.width < MIN_SIZE_PT * s || newBox.height < MIN_SIZE_PT * s ? oldBox : newBox
          }
        />
      </Layer>
    </Stage>
  );
}

/** Hình chữ nhật từ hai góc kéo chuột, cắt theo mép trang. */
function normalize(d: Draft, info: PageInfo): PtRect {
  const clampX = (v: number) => Math.min(Math.max(v, 0), info.width_pt);
  const clampY = (v: number) => Math.min(Math.max(v, 0), info.height_pt);
  const [x0, x1] = [clampX(d.x0), clampX(d.x1)];
  const [y0, y1] = [clampY(d.y0), clampY(d.y1)];
  return { x: Math.min(x0, x1), y: Math.min(y0, y1), width: Math.abs(x1 - x0), height: Math.abs(y1 - y0) };
}

function toScreen(r: PtRect, s: number) {
  return { x: r.x * s, y: r.y * s, width: r.width * s, height: r.height * s };
}

function useImage(url: string | null) {
  const [img, setImg] = useState<HTMLImageElement | null>(null);
  useEffect(() => {
    setImg(null);
    if (!url) return;
    const el = new window.Image();
    el.onload = () => setImg(el);
    el.src = url;
  }, [url]);
  return img;
}
