// Chỗ Chưa chắc: Lần nhắc có thể là của nhiều Thực thể, phần mềm tạm gán cho
// Thực thể được nhắc gần nhất phía trước. Người dùng chọn nó là của ai.
import type { CaseView, EntityId, EntityView, MentionRef, MentionView } from "./engine";

/** Một chỗ Chưa chắc: Lần nhắc và Thực thể đang tạm giữ nó. */
export interface UncertainItem {
  at: MentionRef;
  owner: EntityView;
  mention: MentionView;
}

/** Câu trả lời cho "là ai?": một Thực thể có sẵn, một Thực thể mới, hay không che chỗ này. */
export type Choice = { owner: EntityId } | "new" | "remove";

/** Khoá so một Lần nhắc (cho Set, Map). */
export const mentionKey = (at: MentionRef) => `${at.entity}:${at.index}`;

/** Đếm Lần nhắc Chưa chắc của các Thực thể. */
export function uncertainCount(entities: EntityView[]): number {
  return entities.reduce((n, e) => n + e.needs_review, 0);
}

/** Các chỗ Chưa chắc theo thứ tự trên trang (trang, rồi từ trên xuống, trái sang phải). */
export function uncertainItems(view: CaseView): UncertainItem[] {
  const where = new Map<string, { page: number; y: number; x: number }>();
  for (const r of [...view.regions, ...view.kept_regions]) {
    if (!r.mention) continue;
    const key = mentionKey(r.mention);
    if (!where.has(key)) where.set(key, { page: r.region.page, y: r.region.y, x: r.region.x });
  }
  const items = view.entities.flatMap((owner) =>
    owner.mentions.flatMap((mention, index) =>
      mention.needs_review ? [{ at: { entity: owner.id, index }, owner, mention }] : [],
    ),
  );
  const place = (i: UncertainItem) => where.get(mentionKey(i.at)) ?? { page: i.mention.page, y: 0, x: 0 };
  return items.sort((a, b) => {
    const [p, q] = [place(a), place(b)];
    // Cùng dòng (lệch dưới nửa cỡ chữ) thì xếp trái sang phải.
    return p.page - q.page || (Math.abs(p.y - q.y) > 4 ? p.y - q.y : p.x - q.x);
  });
}
