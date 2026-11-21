// Một trang của Tài liệu với các Vùng che: kéo trên vùng trống để vẽ,
// bấm để chọn, kéo/kéo góc để sửa, Delete/Backspace để xoá.
import { useEffect, useRef, useState } from "react";
import { Image as KImage, Layer, Rect, Stage, Transformer } from "react-konva";
import type Konva from "konva";
import type { PageInfo } from "./engine";

export interface Region {
  id: string;
  page: number;
  x: number;
  y: number;
  width: number;
  height: number;
}

interface Props {
  page: number;
  info: PageInfo;
  imageUrl: string | null;
  /** Số pixel màn hình trên một điểm PDF. */
  scale: number;
  regions: Region[];
  selectedId: string | null;
  onSelect(id: string | null): void;
  onAdd(r: Region): void;
  onChange(r: Region): void;
}

const MIN_SIZE_PT = 3;

export function PageCanvas(p: Props) {
  const image = useImage(p.imageUrl);
  const trRef = useRef<Konva.Transformer>(null);
  const shapeRefs = useRef(new Map<string, Konva.Rect>());
  const [draft, setDraft] = useState<{ x0: number; y0: number; x1: number; y1: number } | null>(null);
  const s = p.scale;

  useEffect(() => {
    const node = p.selectedId ? shapeRefs.current.get(p.selectedId) : undefined;
    trRef.current?.nodes(node ? [node] : []);
  }, [p.selectedId, p.regions]);

  const pointerPt = (e: Konva.KonvaEventObject<MouseEvent>) => {
    const pos = e.target.getStage()!.getPointerPosition()!;
    return { x: pos.x / s, y: pos.y / s };
  };

  return (
    <Stage
      width={p.info.width_pt * s}
      height={p.info.height_pt * s}
      onMouseDown={(e) => {
        if (e.target !== e.target.getStage() && e.target.name() !== "page") return;
        p.onSelect(null);
        const { x, y } = pointerPt(e);
        setDraft({ x0: x, y0: y, x1: x, y1: y });
      }}
      onMouseMove={(e) => {
        if (!draft) return;
        const { x, y } = pointerPt(e);
        setDraft({ ...draft, x1: x, y1: y });
      }}
      onMouseUp={() => {
        if (!draft) return;
        const r = normalize(draft);
        setDraft(null);
        if (r.width >= MIN_SIZE_PT && r.height >= MIN_SIZE_PT) {
          const region = { id: crypto.randomUUID(), page: p.page, ...r };
          p.onAdd(region);
          p.onSelect(region.id);
        }
      }}
      style={{ cursor: "crosshair", boxShadow: "0 1px 6px rgba(0,0,0,.3)", background: "white" }}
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
            x={r.x * s}
            y={r.y * s}
            width={r.width * s}
            height={r.height * s}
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
                width: Math.max(MIN_SIZE_PT, (n.width() * n.scaleX()) / s),
                height: Math.max(MIN_SIZE_PT, (n.height() * n.scaleY()) / s),
              };
              n.scaleX(1);
              n.scaleY(1);
              p.onChange(next);
            }}
          />
        ))}
        {draft && <Rect {...scaled(normalize(draft), s)} fill="rgba(0,0,0,0.4)" stroke="#e11d48" dash={[4, 3]} />}
        <Transformer ref={trRef} rotateEnabled={false} keepRatio={false} />
      </Layer>
    </Stage>
  );
}

function normalize(d: { x0: number; y0: number; x1: number; y1: number }) {
  return {
    x: Math.min(d.x0, d.x1),
    y: Math.min(d.y0, d.y1),
    width: Math.abs(d.x1 - d.x0),
    height: Math.abs(d.y1 - d.y0),
  };
}

function scaled(r: { x: number; y: number; width: number; height: number }, s: number) {
  return { x: r.x * s, y: r.y * s, width: r.width * s, height: r.height * s };
}

function useImage(url: string | null) {
  const [img, setImg] = useState<HTMLImageElement | null>(null);
  useEffect(() => {
    if (!url) return setImg(null);
    const el = new window.Image();
    el.onload = () => setImg(el);
    el.src = url;
  }, [url]);
  return img;
}
