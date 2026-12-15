// Một trang của Tài liệu với các Vùng che: kéo trên vùng trống để vẽ,
// bấm để chọn, kéo/kéo góc để sửa, Delete/Backspace để xoá.
import { useEffect, useRef, useState } from "react";
import { Circle, Layer, Rect, Stage, Text, Transformer } from "react-konva";
import type Konva from "konva";
import {
  SEAL_LABEL,
  type EntityId,
  type LabeledRegion,
  type ManualRegion,
  type MentionRef,
  type PageInfo,
  type Rect as PtRect,
  type RedactionRegion,
} from "./engine";
import { redactionColor } from "./redactionColors";

interface Props {
  /** Trang để gán cho Vùng che mới vẽ (tính theo Hồ sơ dùng chung). */
  page: number;
  info: PageInfo;
  /** `null` khi ảnh trang đang được dựng: chưa cho vẽ để tránh che theo ảnh của trang khác. */
  imageUrl: string | null;
  /** Số pixel màn hình trên một điểm PDF. */
  scale: number;
  /** Vùng che vẽ tay trên trang này (sửa được). */
  regions: ManualRegion[];
  /** Vùng che của Thực thể trên trang này: bán trong suốt kèm Nhãn, không sửa trực tiếp. */
  entityRegions: LabeledRegion[];
  /** Vùng che của các kết quả tìm kiếm trên trang này. */
  hitRegions: RedactionRegion[];
  /** Vị trí Lần nhắc của Thực thể Giữ lại trên trang này: viền nét đứt, không che. */
  keptRegions: LabeledRegion[];
  selectedId: string | null;
  onSelect(id: string | null): void;
  /** Lần nhắc đang chọn (bấm vào Vùng che của Thực thể). */
  selectedMention: MentionRef | null;
  /** Thực thể đang mở trong danh sách: mọi Vùng che của nó được tô sáng. */
  focusedEntity: EntityId | null;
  /** Các Lần nhắc Chưa chắc (khoá `thực thể:chỉ số`): vẽ màu hổ phách, có dấu "?". */
  needsReview: Set<string>;
  onSelectMention(m: MentionRef | null): void;
  onAdd(r: ManualRegion): void;
  onChange(r: ManualRegion): void;
}

const MIN_SIZE_PT = 3;

interface Draft {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

export function PageCanvas(p: Props) {
  const shownUrl = useDecodedImage(p.imageUrl);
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

  // Ảnh trang là thẻ <img> dưới canvas: canvas chỉ vẽ Vùng che, vẽ lại không
  // phải vẽ lại cả ảnh trang lớn.
  return (
    <div className="page-canvas" style={{ width: p.info.width_pt * s, height: p.info.height_pt * s }}>
      {shownUrl && <img className="page-image" src={shownUrl} alt="" draggable={false} />}
      <Stage
        className="page-stage"
        ref={stageRef}
        width={p.info.width_pt * s}
        height={p.info.height_pt * s}
        onMouseDown={(e) => {
          if (!shownUrl) return;
          if (e.target !== e.target.getStage()) return;
          p.onSelect(null);
          p.onSelectMention(null);
          const { x, y } = pointerPt();
          setDraft({ x0: x, y0: y, x1: x, y1: y });
        }}
        onMouseMove={() => {
          if (!draft) return;
          const { x, y } = pointerPt();
          setDraft({ ...draft, x1: x, y1: y });
        }}
        style={{ cursor: shownUrl ? "crosshair" : "wait" }}
      >
        <Layer>
          {p.entityRegions.map((r, i) => (
            <EntityRegion
              key={`e${i}`}
              region={r}
              scale={s}
              selected={sameMention(r.mention, p.selectedMention)}
              focused={r.mention !== null && r.mention.entity === p.focusedEntity}
              needsReview={r.mention !== null && p.needsReview.has(`${r.mention.entity}:${r.mention.index}`)}
              onSelect={() => {
                p.onSelect(null);
                p.onSelectMention(r.mention);
              }}
            />
          ))}
          {p.keptRegions.map((r, i) => {
            const focused = r.mention !== null && r.mention.entity === p.focusedEntity;
            return (
              <Rect
                key={`k${i}`}
                {...toScreen(r.region, s)}
                stroke={sameMention(r.mention, p.selectedMention) ? "#e11d48" : focused ? "#f59e0b" : "#16a34a"}
                strokeWidth={focused ? 2.5 : 1.5}
                dash={[4, 3]}
                fill="rgba(22,163,74,0.05)"
                onMouseDown={(e) => {
                  e.cancelBubble = true;
                  p.onSelect(null);
                  p.onSelectMention(r.mention);
                }}
              />
            );
          })}
          {p.hitRegions.map((r, i) => (
            <Rect key={`h${i}`} {...toScreen(r, s)} stroke="#f59e0b" strokeWidth={2} fill="rgba(245,158,11,0.25)" listening={false} />
          ))}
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
                p.onSelectMention(null);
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
          {p.regions
            .filter((r) => r.seal)
            .map((r) => (
              <LabelText key={`l${r.id}`} rect={r} label={SEAL_LABEL} scale={s} />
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
    </div>
  );
}

/** Màu chỗ Chưa chắc (hổ phách), như `--warn` trong styles.css. */
const UNCERTAIN_STROKE = "#b45309";

/**
 * Vùng che của Thực thể: tô màu preset như Bản đã che (chữ Tên nhãn màu tương
 * phản) kèm Nhãn. Cỡ chữ ở đây chỉ ước lượng; engine vẽ chính xác khi xuất. Chỗ
 * Chưa chắc: giữ màu preset nhưng viền đứt hổ phách và dấu "?" ở góc, để nhận
 * ra ngay trên trang mà không lẫn ô đặc đã duyệt.
 */
function EntityRegion({
  region,
  scale: s,
  selected,
  focused,
  needsReview,
  onSelect,
}: {
  region: LabeledRegion;
  scale: number;
  selected: boolean;
  focused: boolean;
  needsReview: boolean;
  onSelect(): void;
}) {
  const r = region.region;
  const badge = Math.max(5, Math.min(r.height * 0.45, 7)) * s;
  const c = redactionColor(region.color);
  return (
    <>
      <Rect
        {...toScreen(r, s)}
        fill={c.fill}
        stroke={selected ? "#e11d48" : needsReview ? UNCERTAIN_STROKE : focused ? "#f59e0b" : "black"}
        strokeWidth={selected ? 2 : needsReview ? 2 : focused ? 2.5 : 1}
        dash={needsReview ? [5, 3] : undefined}
        onMouseDown={(e) => {
          e.cancelBubble = true;
          onSelect();
        }}
      />
      <LabelText rect={r} label={region.label ?? ""} scale={s} color={c.text} />
      {needsReview && (
        <>
          <Circle
            x={(r.x + r.width) * s}
            y={r.y * s}
            radius={badge}
            fill={UNCERTAIN_STROKE}
            stroke="white"
            strokeWidth={1.5}
            listening={false}
          />
          <Text
            x={(r.x + r.width) * s - badge}
            y={r.y * s - badge}
            width={badge * 2}
            height={badge * 2}
            text="?"
            fontSize={badge * 1.5}
            fontStyle="bold"
            fill="white"
            align="center"
            verticalAlign="middle"
            listening={false}
          />
        </>
      )}
    </>
  );
}

/**
 * Tên nhãn căn giữa ô, màu chữ tương phản với nền ô. Cỡ chữ ở đây chỉ ước
 * lượng; engine vẽ chính xác khi xuất (và nới ô cho vừa chữ).
 */
function LabelText({
  rect: r,
  label,
  scale: s,
  color = "#ffffff",
}: {
  rect: PtRect;
  label: string;
  scale: number;
  color?: string;
}) {
  const preferred = Math.min(Math.max(r.height * 0.7, 5), 11);
  const fits = r.width / (label.length * 0.6 + 0.5);
  const size = Math.max(Math.min(preferred, fits), 4) * s;
  return (
    <Text
      {...toScreen(r, s)}
      text={label}
      fontSize={size}
      fontStyle="bold"
      fill={color}
      align="center"
      verticalAlign="middle"
      wrap="none"
      listening={false}
    />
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

/**
 * Đường dẫn ảnh trang đã giải mã xong, để hiện ngay không giật. Ảnh đổi (cùng
 * trang, độ phân giải khác) thì giữ ảnh cũ tới khi ảnh mới sẵn sàng; `null`
 * (sang trang khác) thì bỏ ngay.
 */
function useDecodedImage(url: string | null): string | null {
  const [shown, setShown] = useState<string | null>(null);
  useEffect(() => {
    if (!url) return setShown(null);
    let cancelled = false;
    const el = new window.Image();
    el.src = url;
    const show = () => !cancelled && setShown(url);
    el.decode().then(show, show);
    return () => {
      cancelled = true;
    };
  }, [url]);
  return shown;
}

function sameMention(a: MentionRef | null, b: MentionRef | null): boolean {
  return a !== null && b !== null && a.entity === b.entity && a.index === b.index;
}
