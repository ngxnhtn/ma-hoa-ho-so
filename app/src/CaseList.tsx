// Màn đầu: danh sách Hồ sơ đã lưu trong app. Bật app là vào đây; mở một Hồ
// sơ thì sang màn Duyệt (mỗi Tài liệu một tab). Tạo Hồ sơ mới bằng cách mở
// PDF (tên lấy theo file đầu tiên, sửa được) hoặc tạo trống rồi thêm sau.
// Mỗi Hồ sơ là một nhóm Tài liệu dùng chung Thực thể và Tên nhãn.
import { useCallback, useEffect, useRef, useState } from "react";
import { ask } from "@tauri-apps/plugin-dialog";
import { FileText, FolderOpen, Pencil, Plus, Trash2 } from "lucide-react";
import {
  caseExportStatus,
  createCase,
  deleteCase,
  listCases,
  pickPdfs,
  renameCase,
  type CaseExportSummary,
  type CaseSummary,
  type StoredCaseId,
} from "./engine";
import { loadPersonRedaction } from "./personRedaction";

export function CaseList(p: { onOpenFiles(paths: string[]): void; onOpenCase(id: StoredCaseId): void }) {
  const [cases, setCases] = useState<CaseSummary[] | null>(null);
  const [creating, setCreating] = useState(false);
  const [notice, setNotice] = useState("");

  const refresh = useCallback(async () => {
    try {
      setCases(await listCases());
    } catch (e) {
      setNotice(`Không đọc được danh sách Hồ sơ: ${e}`);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function onPick() {
    const picked = await pickPdfs();
    if (picked && picked.length > 0) p.onOpenFiles(picked);
  }

  async function onCreate(name: string) {
    setCreating(false);
    if (!name.trim()) return;
    try {
      const id = await createCase(name.trim(), loadPersonRedaction());
      p.onOpenCase(id);
    } catch (e) {
      setNotice(`Không tạo được Hồ sơ: ${e}`);
    }
  }

  return (
    <main className="welcome">
      <div className="welcome-card case-list">
        <FileText size={40} strokeWidth={1.5} className="faint" />
        <h1>Hồ sơ che thông tin cá nhân</h1>
        <p className="muted">Mỗi Hồ sơ là một vụ án: các Tài liệu dùng chung Thực thể và Tên nhãn.</p>
        <div className="actions" style={{ justifyContent: "center", margin: "20px 0 8px" }}>
          <button className="btn btn-primary btn-lg" onClick={() => void onPick()}>
            <FolderOpen size={16} />
            Mở Tài liệu PDF…
          </button>
          <button className="btn btn-lg" onClick={() => setCreating(true)}>
            <Plus size={16} />
            Hồ sơ mới
          </button>
        </div>
        <p className="hint">Kéo thả Tài liệu PDF scan vào đây để tạo Hồ sơ mới, hoặc mở Hồ sơ cũ bên dưới.</p>
        {notice && (
          <p className="error-text" role="status">
            {notice}
          </p>
        )}
        {creating && (
          <CaseNameInput
            initial=""
            placeholder="Tên Hồ sơ mới…"
            onCommit={(n) => void onCreate(n)}
            onCancel={() => setCreating(false)}
          />
        )}
        <ul className="case-rows">
          {cases === null && (
            <li className="muted" style={{ padding: 12 }}>
              Đang đọc danh sách Hồ sơ…
            </li>
          )}
          {cases?.map((c) => (
            <CaseRow
              key={c.id}
              summary={c}
              onOpen={() => p.onOpenCase(c.id)}
              onRename={async (name) => {
                await renameCase(c.id, name);
                await refresh();
              }}
              onDelete={async () => {
                const go = await ask(
                  `Xoá Hồ sơ "${c.name}"? Bản sao PDF và công Duyệt mất theo; file PDF gốc trên máy không bị xoá.`,
                  { title: "Xoá Hồ sơ", kind: "warning", okLabel: "Xoá", cancelLabel: "Giữ lại" },
                );
                if (!go) return;
                await deleteCase(c.id);
                await refresh();
              }}
              onError={setNotice}
            />
          ))}
          {cases?.length === 0 && !creating && <li className="muted">Chưa có Hồ sơ nào.</li>}
        </ul>
      </div>
    </main>
  );
}

/** Một dòng Hồ sơ: tên, số Tài liệu, ngày sửa, chỗ Chưa chắc, trạng thái xuất. */
function CaseRow(p: {
  summary: CaseSummary;
  onOpen(): void;
  onRename(name: string): Promise<void>;
  onDelete(): Promise<void>;
  onError(msg: string): void;
}) {
  const { summary: c } = p;
  const [editing, setEditing] = useState(false);
  const [exporting, setExporting] = useState<CaseExportSummary | null>(null);

  useEffect(() => {
    let cancelled = false;
    void caseExportStatus(c.id)
      .then((s) => !cancelled && setExporting(s))
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [c.id]);

  async function commitRename(name: string) {
    setEditing(false);
    if (!name.trim() || name === c.name) return;
    try {
      await p.onRename(name.trim());
    } catch (e) {
      p.onError(`Không đổi được tên: ${e}`);
    }
  }

  const when = (() => {
    try {
      return new Date(c.modified_at).toLocaleString("vi-VN");
    } catch {
      return c.modified_at;
    }
  })();

  return (
    <li className="case-row">
      <button className="case-row-main" onClick={p.onOpen} title={`Mở Hồ sơ "${c.name}"`}>
        <span className="case-row-name">{c.name}</span>
        <span className="muted">
          {c.document_count} Tài liệu · sửa {when}
        </span>
      </button>
      <span className="case-row-meta">
        {c.needs_review_count > 0 && <span className="badge badge-uncertain">⚠ {c.needs_review_count} chưa chắc</span>}
        {exporting && <ExportLabel summary={exporting} />}
      </span>
      <span className="case-row-actions">
        {editing ? (
          <CaseNameInput initial={c.name} onCommit={(n) => void commitRename(n)} onCancel={() => setEditing(false)} />
        ) : (
          <button className="btn btn-ghost btn-icon btn-sm" onClick={() => setEditing(true)} title="Đổi tên Hồ sơ" aria-label={`Đổi tên ${c.name}`}>
            <Pencil size={14} />
          </button>
        )}
        <button
          className="btn btn-ghost btn-icon btn-sm"
          onClick={() => void p.onDelete().catch((e) => p.onError(`Không xoá được: ${e}`))}
          title="Xoá Hồ sơ"
          aria-label={`Xoá ${c.name}`}
        >
          <Trash2 size={14} />
        </button>
      </span>
    </li>
  );
}

/** Trạng thái xuất gộp của Hồ sơ: Chưa xuất / Đã xuất / Đã sửa sau lần xuất. */
function ExportLabel(p: { summary: CaseExportSummary }) {
  const { total, exported, modified } = p.summary;
  if (total === 0) return <span className="muted">Chưa có Tài liệu</span>;
  if (exported === 0) return <span className="badge">Chưa xuất</span>;
  if (modified > 0) return <span className="badge badge-warn">Đã sửa sau lần xuất</span>;
  if (exported < total) return <span className="badge">Đã xuất {exported}/{total}</span>;
  return <span className="badge badge-accent">Đã xuất</span>;
}

/** Ô nhập tên Hồ sơ (tạo mới, đổi tên): Enter để xong, Esc để thôi. */
export function CaseNameInput(p: {
  initial: string;
  placeholder?: string;
  onCommit(name: string): void;
  onCancel(): void;
}) {
  const [value, setValue] = useState(p.initial);
  const done = useRef(false);
  const commitOnce = (name: string) => {
    if (done.current) return;
    done.current = true;
    p.onCommit(name);
  };
  return (
    <input
      className="field"
      // eslint-disable-next-line jsx-a11y/no-autofocus
      autoFocus
      value={value}
      placeholder={p.placeholder ?? "Tên Hồ sơ…"}
      onChange={(e) => setValue(e.target.value)}
      onKeyDown={(e) => {
        if (e.key === "Enter") commitOnce(value);
        else if (e.key === "Escape") {
          done.current = true;
          p.onCancel();
        }
      }}
      onBlur={() => commitOnce(value)}
      aria-label={p.placeholder ?? "Tên Hồ sơ"}
    />
  );
}
