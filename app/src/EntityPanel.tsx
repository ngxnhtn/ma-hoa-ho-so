// Thẻ Thực thể của cột phải. Đầu thẻ: ô lọc, chip lọc (Trang này, Giữ lại),
// cách xếp và Cách che Người. Dưới: danh sách Thực thể (nhóm theo Nhãn che
// thu gọn được, hoặc phẳng), rồi nhóm Vùng che không gắn Thực thể. Bấm một
// Thực thể thì màn chi tiết (EntityDetail) thay chỗ danh sách.
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { ChevronDown, ChevronRight, Eye, EyeOff, Search, Tags, Trash2, TriangleAlert } from "lucide-react";
import { LabelChip } from "./LabelChip";
import { RoleSelect } from "./RoleSelect";
import { redactionColor } from "./redactionColors";
import { MOD_NAME, SHIFT_KEY } from "./platform";
import type { Choice } from "./NeedsReview";
import {
  SEAL_LABEL,
  type EntityEdit,
  type EntityId,
  type RedactionColor,
  type EntityType,
  type EntityTypeInfo,
  type EntityView,
  type ManualRegion,
  type MentionRef,
  type PersonRedaction,
  type CaseDocumentInfo,
} from "./engine";
import { SEAL_COLOR, TYPE_COLOR } from "./entityTypeColors";
import { EntityDetail } from "./EntityDetail";
import { PERSON_REDACTIONS } from "./personRedaction";
import { ENTITY_SORTS, useEntitySort, type EntitySort } from "./sidePrefs";

interface Props {
  entityTypes: EntityTypeInfo[];
  entities: EntityView[];
  /** Vùng che không gắn Thực thể: vẽ tay và con dấu. */
  manualRegions: ManualRegion[];
  /** OCR đã xong (Hồ sơ đã có). */
  caseReady: boolean;
  /** Trang đầu và sau trang cuối của Tài liệu đang xem, tính theo Hồ sơ. */
  docStart: number;
  docEnd: number;
  /** Các Tài liệu của Hồ sơ (để nhóm Lần nhắc); Tài liệu đang xem. */
  documents: CaseDocumentInfo[];
  currentDoc: number;
  /** `null` khi chưa có Hồ sơ. */
  personRedaction: PersonRedaction | null;
  onPersonRedaction(style: PersonRedaction): void;
  /** Chỉ hiện Thực thể mang Nhãn che này (thẻ Người lọc sẵn); `null`: hiện toàn bộ. */
  typeFilter: EntityType | null;
  /** Chip lọc lúc mới mở thẻ; mặc định "Tài liệu này" (thẻ Người: "Cả Hồ sơ", khớp huy hiệu đếm cả Hồ sơ). */
  defaultChip?: Chip;
  /** Hiện dropdown Vai trò trên mỗi dòng (thẻ Người); màn chi tiết Người luôn có. */
  showRole: boolean;
  /** Gán vai trò cho Người (một bước Hoàn tác). */
  onRole(id: EntityId, role: string | null): Promise<void>;
  /** Đặt màu che (một bước Hoàn tác). */
  onColor(id: EntityId, color: RedactionColor): Promise<void>;
  /** Thao tác hàng loạt trên các Thực thể đã chọn (mỗi thao tác một bước Hoàn tác); trả `false` khi lỗi để giữ lựa chọn. */
  onKeepMany(ids: EntityId[], kept: boolean): Promise<boolean>;
  onTypeMany(ids: EntityId[], type: EntityType): Promise<boolean>;
  onRemoveMany(ids: EntityId[]): Promise<boolean>;
  onMergeMany(ids: EntityId[], into: EntityId): Promise<boolean>;
  /** Thực thể đang mở ở màn chi tiết (tô sáng trên trang). */
  open: EntityId | null;
  onOpen(id: EntityId | null): void;
  /** Lần nhắc đang chọn trên trang. */
  selectedMention: MentionRef | null;
  /** Vùng che vẽ tay đang chọn trên trang. */
  selectedRegion: string | null;
  onSelectRegion(region: ManualRegion): void;
  /** Nhảy tới một Lần nhắc và chọn nó trên trang. */
  onGoToMention(at: MentionRef, page: number): void;
  /** Tìm chữ trong Tài liệu để che (sang thẻ Tìm để che); `ignoreDiacritics`: chữ gõ không dấu. */
  onSearchText(text: string, ignoreDiacritics: boolean): void;
  onRemove(id: EntityId): void;
  onKeep(id: EntityId, kept: boolean): void;
  /** Ném lỗi khi Tên nhãn trùng (khi đó không đổi gì). */
  onEdit(id: EntityId, edit: EntityEdit): Promise<void>;
  onMerge(from: EntityId, into: EntityId): Promise<void>;
  onSplit(id: EntityId, indices: number[]): Promise<void>;
  onRemoveMention(at: MentionRef): Promise<void>;
  /** Trả lời "là ai?" cho một chỗ Chưa chắc (ở màn chi tiết). */
  onChoose(at: MentionRef, choice: Choice): void;
}

/** Chip lọc: mỗi lúc một chip. Mặc định chỉ Tài liệu đang xem. */
export type Chip = "doc" | "all" | "kept";

type Row = { kind: "entity"; entity: EntityView } | { kind: "region"; region: ManualRegion };

/** Một nhóm của danh sách; `title` rỗng: không có tiêu đề (danh sách phẳng). */
interface Section {
  key: string;
  title: string;
  color: string;
  rows: Row[];
}

const REGIONS_KEY = "regions";
const PLAIN_REGION = "Ô đen không chữ";

export function EntityPanel(p: Props) {
  const [query, setQuery] = useState("");
  const [chip, setChip] = useState<Chip>(p.defaultChip ?? "doc");
  const [sort, setSort] = useEntitySort();
  const [collapsed, setCollapsed] = useState<Set<string>>(new Set());
  /** Các Thực thể đang chọn để làm hàng loạt (⇧/⌘ bấm hoặc ô chọn). */
  const [selected, setSelected] = useState<Set<EntityId>>(new Set());
  /** Thực thể vừa bấm chọn: mốc cho ⇧ bấm chọn dải. */
  const lastClicked = useRef<EntityId | null>(null);
  const listRef = useRef<HTMLDivElement>(null);
  /** Chỗ đang cuộn của danh sách (cả khi màn chi tiết mở từ trang), để quay lại đúng chỗ. */
  const savedScroll = useRef(0);
  /** Thực thể vừa xem ở màn chi tiết: quay lại thì đưa con trỏ phím về dòng của nó. */
  const lastOpen = useRef<EntityId | null>(null);
  /** Màn chi tiết mở từ danh sách (không phải từ trang): đưa con trỏ phím vào đó. */
  const openedFromList = useRef(false);

  const typeName = (t: EntityType) => p.entityTypes.find((x) => x.id === t)?.name ?? t;
  const needle = fold(query.trim());
  /** Đang gõ lọc: mọi nhóm mở ra, để không kết quả nào bị nhóm thu gọn che mất. */
  const searching = needle !== "";

  const inDoc = (casePage: number) => casePage >= p.docStart && casePage < p.docEnd;
  /** Vùng làm việc của thẻ: lọc sẵn theo Nhãn che (thẻ Người) thì Vùng che vẽ
   * tay không gắn Thực thể cũng ẩn theo, vì nó không mang Nhãn che nào. */
  const pool = useMemo(
    () => (p.typeFilter ? p.entities.filter((e) => e.entity_type === p.typeFilter) : p.entities),
    [p.entities, p.typeFilter],
  );
  const poolRegions = useMemo(() => (p.typeFilter ? [] : p.manualRegions), [p.manualRegions, p.typeFilter]);
  const entityMatches = (e: EntityView) =>
    (!needle ||
      [e.value, e.label ?? "", e.category ?? "", e.role ?? "", ...e.mentions.map((m) => m.text)].some((s) =>
        fold(s).includes(needle),
      )) &&
    (chip === "all" ||
      (chip === "doc" && e.mentions.some((m) => inDoc(m.page))) ||
      (chip === "kept" && e.kept));
  const regionMatches = (r: ManualRegion) =>
    (!needle || fold(regionName(r)).includes(needle)) && (chip === "all" || (chip === "doc" && inDoc(r.page)));

  const sections = useMemo(
    () => buildSections(pool.filter(entityMatches), poolRegions.filter(regionMatches), sort, p.entityTypes),
    // entityMatches, regionMatches chỉ đổi theo các giá trị dưới đây.
    [pool, poolRegions, sort, p.entityTypes, needle, chip, p.docStart, p.docEnd],
  );
  const isOpen = (s: Section) => searching || !s.title || !collapsed.has(s.key);
  /** Các Thực thể đang hiện, theo thứ tự trên màn: ‹ › ở màn chi tiết đi theo thứ tự này. */
  const shown = sections.filter(isOpen).flatMap((s) => s.rows.flatMap((r) => (r.kind === "entity" ? [r.entity.id] : [])));

  /** Số Lần nhắc của Thực thể trong Tài liệu đang xem. */
  const inDocCount = (e: EntityView) => e.mentions.filter((m) => inDoc(m.page)).length;

  const counts: Record<Chip, number> = {
    doc:
      pool.filter((e) => e.mentions.some((m) => inDoc(m.page))).length +
      poolRegions.filter((r) => inDoc(r.page)).length,
    all: pool.length + poolRegions.length,
    kept: pool.filter((e) => e.kept).length,
  };

  const openEntity = pool.find((e) => e.id === p.open) ?? null;

  // Chỉ giữ lựa chọn cho các dòng đang hiện (bỏ dòng bị ẩn, xoá, gộp hay Hoàn tác).
  const shownKey = shown.join(",");
  useEffect(() => {
    setSelected((prev) => {
      if (prev.size === 0) return prev;
      const valid = new Set(shown.filter((id) => prev.has(id)));
      return valid.size === prev.size ? prev : valid;
    });
  }, [shownKey]);

  // Quay lại từ màn chi tiết: về đúng chỗ đang cuộn, con trỏ phím ở dòng vừa xem.
  useLayoutEffect(() => {
    if (openEntity) return;
    openedFromList.current = false;
    const list = listRef.current;
    if (!list) return;
    list.scrollTop = savedScroll.current;
    if (lastOpen.current !== null) {
      list.querySelector<HTMLElement>(`[data-entity="${lastOpen.current}"]`)?.focus({ preventScroll: true });
      lastOpen.current = null;
    }
  }, [openEntity]);

  function open(id: EntityId) {
    openedFromList.current = true;
    p.onOpen(id);
  }

  /** Chọn/bỏ chọn một dòng; `range` (⇧ bấm) chọn cả dải từ dòng vừa bấm mốc. */
  function toggleSelected(id: EntityId, range: boolean) {
    setSelected((prev) => {
      if (range) {
        const anchor = lastClicked.current;
        const a = anchor === null ? -1 : shown.indexOf(anchor);
        const b = shown.indexOf(id);
        if (a >= 0 && b >= 0) {
          const [lo, hi] = a < b ? [a, b] : [b, a];
          return new Set(shown.slice(lo, hi + 1));
        }
        return new Set([id]);
      }
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
    // ⇧ bấm giữ mốc cũ để bấm tiếp vẫn nới từ mốc đó; chưa có mốc thì lấy dòng này.
    if (!range || lastClicked.current === null || !shown.includes(lastClicked.current)) lastClicked.current = id;
  }

  function clearSelection() {
    setSelected(new Set());
    lastClicked.current = null;
  }

  /** Chạy thao tác hàng loạt; xong mới bỏ chọn, lỗi thì giữ lựa chọn để làm lại. */
  async function runBulk(action: () => Promise<boolean>) {
    if (await action()) clearSelection();
  }

  if (openEntity) {
    const at = shown.indexOf(openEntity.id);
    const go = (i: number) => p.onOpen(shown[i]);
    return (
      <EntityDetail
        entity={openEntity}
        takeFocus={openedFromList.current}
        entityTypes={p.entityTypes}
        entities={pool}
        position={at >= 0 ? { index: at, total: shown.length } : null}
        onPrev={at > 0 ? () => go(at - 1) : null}
        onNext={at >= 0 && at < shown.length - 1 ? () => go(at + 1) : null}
        onBack={() => {
          lastOpen.current = openEntity.id;
          p.onOpen(null);
        }}
        selectedMention={p.selectedMention?.entity === openEntity.id ? p.selectedMention.index : null}
        onGoToMention={p.onGoToMention}
        onKeep={p.onKeep}
        onRemove={p.onRemove}
        onEdit={p.onEdit}
        onMerge={p.onMerge}
        onSplit={p.onSplit}
        onChoose={p.onChoose}
        onRemoveMention={p.onRemoveMention}
        onRole={(id, role) => p.onRole(id, role)}
        onColor={p.onColor}
        documents={p.documents}
        currentDoc={p.currentDoc}
      />
    );
  }

  /** Tên Nhãn che đang lọc sẵn (thẻ Người: "Tên người"); `null`: không lọc. */
  const filterName = p.typeFilter ? (p.entityTypes.find((t) => t.id === p.typeFilter)?.name ?? p.typeFilter) : null;

  // Thẻ lọc sẵn mà chưa có gì vẫn hiện đủ ô lọc, chip, cách xếp (để đổi chip,
  // tìm, hoặc sang Đề xuất che) thay vì một khung trống; chỉ thẻ Thực thể mới
  // cần khung trống riêng khi Hồ sơ chưa có gì.
  if (!p.typeFilter && pool.length === 0 && poolRegions.length === 0) {
    return (
      <div className="empty">
        <Tags size={28} strokeWidth={1.5} className="empty-icon" />
        <p>{p.caseReady ? (filterName ? `Chưa có ${filterName} nào.` : "Chưa có Thực thể nào.") : "Chờ OCR xong để duyệt Thực thể."}</p>
        {p.caseReady && (
          <p className="hint" style={{ marginTop: 4 }}>
            Bôi đen chữ trên trang, dùng Tìm để che, hoặc bấm Đề xuất che để nhận diện tự động.
          </p>
        )}
      </div>
    );
  }

  const toggle = (key: string) =>
    setCollapsed((c) => {
      const n = new Set(c);
      if (n.has(key)) n.delete(key);
      else n.add(key);
      return n;
    });
  const flat = sort !== "type";
  const nothing = sections.every((s) => s.rows.length === 0);
  /** Các Thực thể đang chọn còn trong thẻ này, theo thứ tự danh sách. */
  const selectedEntities = pool.filter((e) => selected.has(e.id));
  const selectedIds = selectedEntities.map((e) => e.id);
  const allKept = selectedEntities.length > 0 && selectedEntities.every((e) => e.kept);
  const anyKept = selectedEntities.some((e) => e.kept);
  const sameKindForMerge =
    selectedEntities.length >= 2 &&
    selectedEntities.every((e) => e.entity_type === selectedEntities[0].entity_type && e.kept === selectedEntities[0].kept);
  /** Các Thực thể cùng Nhãn che, cùng trạng thái Giữ lại/Che có thể nhận gộp (trong nhóm chọn hoặc ngoài). */
  const mergeCandidates = sameKindForMerge
    ? pool.filter((e) => e.entity_type === selectedEntities[0].entity_type && e.kept === selectedEntities[0].kept)
    : [];
  const otherMergeTargets = mergeCandidates.filter((e) => !selected.has(e.id));
  const mergeOption = (o: EntityView) => (
    <option key={o.id} value={o.id}>
      {o.label ?? "Giữ lại"} — {o.value}
    </option>
  );
  const mergeTitle =
    selectedEntities.length < 2
      ? "Chọn từ 2 Thực thể trở lên để gộp"
      : sameKindForMerge
        ? "Gộp các Thực thể đã chọn vào một Thực thể (trong nhóm chọn hoặc Thực thể khác)"
        : "Chỉ gộp được các Thực thể cùng Nhãn che và cùng trạng thái Giữ lại/Che";

  return (
    <>
      <div className="list-tools">
        <div className="filter-field">
          <Search size={14} className="filter-icon" />
          <input
            className="field"
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Escape" && query) {
                e.stopPropagation();
                setQuery("");
              }
              if (e.key === "ArrowDown") {
                e.preventDefault();
                listRef.current?.querySelector<HTMLElement>("[data-row]")?.focus();
              }
            }}
            placeholder="Lọc theo tên, Tên nhãn, chữ…"
            aria-label="Lọc danh sách Thực thể"
          />
        </div>
        <div className="chips" role="group" aria-label="Lọc theo trạng thái">
          {CHIPS.map((c) => (
            <button
              key={c.id}
              className="chip"
              aria-pressed={chip === c.id}
              onClick={() => setChip(chip === c.id ? "all" : c.id)}
              title={c.title}
            >
              {c.name}
              <span className="chip-count">{counts[c.id]}</span>
            </button>
          ))}
        </div>
        <div className="list-options">
          <label className="inline-select">
            <span>Xếp</span>
            <select className="field field-sm" value={sort} onChange={(e) => setSort(e.target.value as EntitySort)}>
              {ENTITY_SORTS.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name}
                </option>
              ))}
            </select>
          </label>
          {p.personRedaction && (
            <label className="inline-select" title="Cách che Người của Hồ sơ này">
              <span>Che Người</span>
              <select
                className="field field-sm"
                value={p.personRedaction}
                onChange={(e) => p.onPersonRedaction(e.target.value as PersonRedaction)}
              >
                {PERSON_REDACTIONS.map((o) => (
                  <option key={o.id} value={o.id} title={`${o.title}, ví dụ: ${o.example}`}>
                    {o.name}
                  </option>
                ))}
              </select>
            </label>
          )}
        </div>
      </div>
      {selectedEntities.length > 0 && (
        <div className="bulk-bar" role="region" aria-label="Thao tác với Thực thể đã chọn">
          <div className="bulk-head">
            <span>
              Đã chọn <b>{selectedEntities.length}</b>
            </span>
            <button className="btn btn-ghost btn-sm" onClick={clearSelection}>
              Bỏ chọn
            </button>
          </div>
          <div className="bulk-actions">
            <button
              className="btn btn-sm"
              disabled={allKept}
              onClick={() => void runBulk(() => p.onKeepMany(selectedIds, true))}
              title="Giữ lại: không che các Thực thể đã chọn"
            >
              Giữ lại
            </button>
            <button
              className="btn btn-sm"
              disabled={!anyKept}
              onClick={() => void runBulk(() => p.onKeepMany(selectedIds, false))}
              title="Che lại các Thực thể đã chọn"
            >
              Che lại
            </button>
            <select
              className="field field-sm"
              value=""
              aria-label="Đổi Nhãn che cho Thực thể đã chọn"
              title="Đổi Nhãn che cho mọi Thực thể đã chọn"
              onChange={(ev) => {
                const t = ev.target.value as EntityType;
                if (t) void runBulk(() => p.onTypeMany(selectedIds, t));
              }}
            >
              <option value="">Đổi Nhãn che…</option>
              {p.entityTypes.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.name}
                </option>
              ))}
            </select>
            <select
              className="field field-sm"
              value=""
              disabled={!sameKindForMerge}
              aria-label="Gộp Thực thể đã chọn vào…"
              title={mergeTitle}
              onChange={(ev) => {
                const into = Number(ev.target.value);
                if (into) void runBulk(() => p.onMergeMany(selectedIds, into));
              }}
            >
              <option value="">{sameKindForMerge ? "Gộp vào…" : "Gộp…"}</option>
              {sameKindForMerge && (
                <>
                  <optgroup label="Trong nhóm đã chọn">{selectedEntities.map(mergeOption)}</optgroup>
                  {otherMergeTargets.length > 0 && (
                    <optgroup label="Thực thể khác">{otherMergeTargets.map(mergeOption)}</optgroup>
                  )}
                </>
              )}
            </select>
            <button
              className="btn btn-danger btn-sm"
              onClick={() => void runBulk(() => p.onRemoveMany(selectedIds))}
              title="Xoá các Thực thể đã chọn (Hoàn tác được)"
            >
              Xoá
            </button>
          </div>
        </div>
      )}
      <div
        className="list-scroll"
        ref={listRef}
        onKeyDown={moveFocus}
        onScroll={(e) => (savedScroll.current = e.currentTarget.scrollTop)}
      >
        {nothing && <p className="hint list-empty">{emptyText(chip, searching, filterName)}</p>}
        {sections.map((s) =>
          s.rows.length === 0 ? null : (
            <section key={s.key} aria-label={s.title || "Thực thể"}>
              {s.title && (
                <button
                  className="group-title"
                  data-row
                  aria-expanded={isOpen(s)}
                  onClick={() => toggle(s.key)}
                  disabled={searching}
                  title={searching ? "Đang lọc: mọi nhóm đều mở" : isOpen(s) ? "Thu gọn" : "Mở ra"}
                >
                  {isOpen(s) ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                  <span className="type-dot" style={{ background: s.color }} />
                  <span className="group-name">{s.title}</span>
                  <span className="group-count">{s.rows.length}</span>
                </button>
              )}
              {isOpen(s) && (
                <ul className="list">
                  {s.rows.map((r) =>
                    r.kind === "entity" ? (
                      <EntityRow
                        key={`e${r.entity.id}`}
                        entity={r.entity}
                        inDoc={chip === "doc" ? inDocCount(r.entity) : null}
                        typeName={flat ? typeName(r.entity.entity_type) : null}
                        selected={selected.has(r.entity.id)}
                        onToggleSelect={(range) => toggleSelected(r.entity.id, range)}
                        onOpen={() => open(r.entity.id)}
                        onKeep={p.onKeep}
                        onRemove={p.onRemove}
                        showRole={p.showRole}
                        onRole={(id, role) => void p.onRole(id, role)}
                      />
                    ) : (
                      <RegionRow
                        key={`r${r.region.id}`}
                        region={r.region}
                        selected={r.region.id === p.selectedRegion}
                        onSelect={() => p.onSelectRegion(r.region)}
                      />
                    ),
                  )}
                </ul>
              )}
            </section>
          ),
        )}
        {searching && p.caseReady && (
          <button className="search-text-row" data-row onClick={() => p.onSearchText(query.trim(), fold(query) === query.toLowerCase())}>
            <Search size={14} />
            <span>
              Tìm “<b>{query.trim()}</b>” trong Tài liệu để che…
            </span>
          </button>
        )}
      </div>
    </>
  );
}

const CHIPS: { id: Chip; name: string; title: string }[] = [
  { id: "doc", name: "Tài liệu này", title: "Thực thể có Lần nhắc, Vùng che ở Tài liệu đang xem" },
  { id: "all", name: "Cả Hồ sơ", title: "Mọi Thực thể và Vùng che" },
  { id: "kept", name: "Giữ lại", title: "Thực thể Giữ lại (không che)" },
];

function emptyText(chip: Chip, searching: boolean, filterName: string | null): string {
  if (searching) return "Không có Thực thể nào khớp.";
  if (filterName) return chip === "doc" ? `Tài liệu này chưa có ${filterName} nào.` : `Chưa có ${filterName} nào.`;
  if (chip === "doc") return "Tài liệu này chưa che gì.";
  if (chip === "kept") return "Không có Thực thể nào Giữ lại.";
  return "Không có gì.";
}

/** Chia nhóm theo cách xếp: theo Nhãn che, hoặc một danh sách phẳng; Vùng che không gắn Thực thể luôn ở cuối. */
function buildSections(
  entities: EntityView[],
  regions: ManualRegion[],
  sort: EntitySort,
  entityTypes: EntityTypeInfo[],
): Section[] {
  // Engine trả về theo Nhãn che, trong nhóm theo thứ tự xuất hiện.
  const sections: Section[] =
    sort === "type"
      ? entityTypes.map((t) => ({
          key: t.id,
          title: t.name,
          color: TYPE_COLOR[t.id],
          rows: entities.filter((e) => e.entity_type === t.id).map((entity) => ({ kind: "entity" as const, entity })),
        }))
      : [
          {
            key: "all",
            title: "",
            color: "",
            rows: [...entities]
              .sort((a, b) => (sort === "mentions" ? b.mention_count - a.mention_count : 0) || a.appearance - b.appearance)
              .map((entity) => ({ kind: "entity" as const, entity })),
          },
        ];
  const placed = [...regions].sort((a, b) => a.page - b.page || a.y - b.y || a.x - b.x);
  sections.push({
    key: REGIONS_KEY,
    title: "Vùng che không gắn Thực thể",
    color: "var(--text)",
    rows: placed.map((region) => ({ kind: "region" as const, region })),
  });
  return sections;
}

function EntityRow({
  entity: e,
  /** Số Lần nhắc trong Tài liệu đang xem; `null`: hiện tổng số. */
  inDoc,
  typeName,
  selected,
  onToggleSelect,
  onOpen,
  onKeep,
  onRemove,
  showRole,
  onRole,
}: {
  entity: EntityView;
  inDoc: number | null;
  /** Tên Nhãn che, khi danh sách không chia nhóm theo Nhãn che. */
  typeName: string | null;
  selected: boolean;
  onToggleSelect(range: boolean): void;
  onOpen(): void;
  onKeep(id: EntityId, kept: boolean): void;
  onRemove(id: EntityId): void;
  /** Hiện dropdown Vai trò dưới dòng (thẻ Người). */
  showRole: boolean;
  onRole(id: EntityId, role: string | null): void;
}) {
  const pages = [...new Set(e.mentions.map((m) => m.page))];
  const meta = [
    typeName,
    e.category,
    inDoc === null || inDoc === e.mention_count ? `${e.mention_count} Lần nhắc` : `${inDoc} ở đây · ${e.mention_count} cả Hồ sơ`,
    pageRanges(pages),
  ].filter(Boolean);
  const needsReview = e.needs_review > 0;
  return (
    <li>
      <div className={`entity-row${selected ? " selected" : ""}${e.kept ? " kept" : ""}${needsReview ? " uncertain" : ""}`}>
        <input
          type="checkbox"
          className="entity-check"
          checked={selected}
          onClick={(ev) => {
            if (ev.shiftKey) {
              ev.preventDefault();
              onToggleSelect(true);
            }
          }}
          onChange={() => onToggleSelect(false)}
          aria-label={`Chọn ${e.value}`}
          title={`Chọn để làm hàng loạt (${SHIFT_KEY} bấm vào dòng để chọn dải, ${MOD_NAME} bấm để chọn thêm)`}
        />
        <button
          className="entity-main"
          data-row
          data-entity={e.id}
          onClick={(ev) => {
            if (ev.shiftKey) {
              ev.preventDefault();
              onToggleSelect(true);
            } else if (ev.metaKey || ev.ctrlKey) {
              ev.preventDefault();
              onToggleSelect(false);
            } else {
              onOpen();
            }
          }}
          title={`Xem chi tiết và các Lần nhắc (${SHIFT_KEY}/${MOD_NAME} bấm để chọn nhiều)`}
        >
          {typeName && <span className="type-dot" style={{ background: redactionColor(e.color).fill }} />}
          <span className="entity-text">
            <span className="entity-value">{e.value}</span>
            <span className="entity-meta">
              {needsReview && (
                <span className="entity-uncertain">
                  <TriangleAlert size={10} />
                  {e.needs_review} chỗ chưa chắc
                </span>
              )}
              {meta.join(" · ")}
            </span>
          </span>
          <LabelChip entity={e} />
        </button>
        <span className="row-actions">
          <button
            className="btn btn-ghost btn-icon btn-sm"
            aria-pressed={e.kept}
            onClick={() => onKeep(e.id, !e.kept)}
            title={e.kept ? "Đang Giữ lại (không che). Bấm để che lại" : "Giữ lại: không che Thực thể này"}
            aria-label={e.kept ? "Che lại" : "Giữ lại"}
          >
            {e.kept ? <EyeOff size={14} /> : <Eye size={14} />}
          </button>
          <button
            className="btn btn-danger btn-icon btn-sm"
            onClick={() => onRemove(e.id)}
            title="Xoá Thực thể: các Lần nhắc của nó sẽ không còn bị che (Hoàn tác được)"
            aria-label="Xoá"
          >
            <Trash2 size={14} />
          </button>
        </span>
      </div>
      {showRole && e.entity_type === "Person" && (
        <div className="entity-role">
          <RoleSelect value={e.role} onChange={(r) => onRole(e.id, r)} />
        </div>
      )}
    </li>
  );
}

function RegionRow({ region: r, selected, onSelect }: { region: ManualRegion; selected: boolean; onSelect(): void }) {
  return (
    <li>
      <div className={`entity-row${selected ? " selected" : ""}`}>
        <button className="entity-main" data-row onClick={onSelect} title="Xem trên trang và chọn Vùng che này">
          <span className="type-dot" style={{ background: r.seal ? SEAL_COLOR : "var(--text)" }} />
          <span className="entity-text">
            <span className="entity-value">{regionName(r)}</span>
            <span className="entity-meta">tr. {r.page + 1}</span>
          </span>
        </button>
      </div>
    </li>
  );
}

function regionName(r: ManualRegion): string {
  return r.seal ? SEAL_LABEL : PLAIN_REGION;
}

/** ↑↓ đi giữa các dòng (và tiêu đề nhóm) của danh sách. */
function moveFocus(e: React.KeyboardEvent<HTMLElement>) {
  if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
  const rows = [...e.currentTarget.querySelectorAll<HTMLElement>("[data-row]:not(:disabled)")];
  const i = rows.indexOf(document.activeElement as HTMLElement);
  const next = i < 0 ? rows[0] : rows[e.key === "ArrowDown" ? i + 1 : i - 1];
  if (!next) return;
  e.preventDefault();
  next.focus();
}

/** "tr. 1–3, 5": các trang (đếm từ 0) gộp thành khoảng liền. */
export function pageRanges(pages: number[]): string {
  const sorted = [...new Set(pages)].sort((a, b) => a - b);
  const parts: string[] = [];
  for (let i = 0; i < sorted.length; ) {
    let j = i;
    while (j + 1 < sorted.length && sorted[j + 1] === sorted[j] + 1) j++;
    parts.push(j > i ? `${sorted[i] + 1}–${sorted[j] + 1}` : `${sorted[i] + 1}`);
    i = j + 1;
  }
  return parts.length ? `tr. ${parts.join(", ")}` : "";
}

/** Chữ để so khi lọc: chữ thường, bỏ dấu ("Hùng" và "hung" như nhau). */
function fold(s: string): string {
  return s.normalize("NFD").replace(/\p{M}/gu, "").replace(/đ/gi, "d").toLowerCase();
}
