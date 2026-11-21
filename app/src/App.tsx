import { useCallback, useEffect, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { PageCanvas, type Region } from "./PageCanvas";
import { defaultOutputPath, exportRedacted, openDocument, renderPage, type PageInfo } from "./engine";

/** Độ phân giải ảnh hiển thị; xuất file luôn dùng độ phân giải gốc. */
const VIEW_DPI = 144;

export function App() {
  const [path, setPath] = useState<string | null>(null);
  const [pages, setPages] = useState<PageInfo[]>([]);
  const [page, setPage] = useState(0);
  const [zoom, setZoom] = useState(1);
  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const [regions, setRegions] = useState<Region[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [status, setStatus] = useState("");

  useEffect(() => {
    if (!path || pages.length === 0) return;
    let url: string | null = null;
    let cancelled = false;
    renderPage(page, VIEW_DPI)
      .then((u) => {
        url = u;
        if (!cancelled) setImageUrl(u);
      })
      .catch((e) => setStatus(`Lỗi hiển thị trang: ${e}`));
    return () => {
      cancelled = true;
      if (url) URL.revokeObjectURL(url);
    };
  }, [path, pages, page]);

  const deleteSelected = useCallback(() => {
    setRegions((rs) => rs.filter((r) => r.id !== selectedId));
    setSelectedId(null);
  }, [selectedId]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.key === "Delete" || e.key === "Backspace") && selectedId) deleteSelected();
      if (e.key === "PageDown" || e.key === "ArrowRight") setPage((p) => Math.min(p + 1, pages.length - 1));
      if (e.key === "PageUp" || e.key === "ArrowLeft") setPage((p) => Math.max(p - 1, 0));
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [selectedId, deleteSelected, pages.length]);

  async function onOpen() {
    const picked = await open({ multiple: false, filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (!picked) return;
    try {
      const info = await openDocument(picked);
      setPath(picked);
      setPages(info);
      setPage(0);
      setRegions([]);
      setSelectedId(null);
      setStatus(`${info.length} trang`);
    } catch (e) {
      setStatus(`Không mở được Tài liệu: ${e}`);
    }
  }

  async function onExport() {
    if (!path) return;
    const output = await save({
      defaultPath: await defaultOutputPath(path),
      filters: [{ name: "PDF", extensions: ["pdf"] }],
    });
    if (!output) return;
    setStatus("Đang xuất…");
    try {
      await exportRedacted(
        regions.map(({ page, x, y, width, height }) => ({ page, x, y, width, height })),
        output,
      );
      setStatus(`Đã xuất Bản đã che: ${output}`);
    } catch (e) {
      setStatus(`Xuất thất bại: ${e}`);
    }
  }

  const info = pages[page];
  const scale = (VIEW_DPI / 72) * zoom * (1 / window.devicePixelRatio);
  const onPage = regions.filter((r) => r.page === page);

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100vh", fontFamily: "system-ui, sans-serif" }}>
      <header style={{ display: "flex", gap: 8, alignItems: "center", padding: 8, borderBottom: "1px solid #ddd" }}>
        <button onClick={onOpen}>Mở Tài liệu…</button>
        <button onClick={onExport} disabled={!path}>
          Xuất Bản đã che…
        </button>
        {path && (
          <>
            <span style={{ marginLeft: 16 }}>
              <button onClick={() => setPage((p) => Math.max(p - 1, 0))} disabled={page === 0}>
                ‹
              </button>{" "}
              Trang {page + 1}/{pages.length}{" "}
              <button onClick={() => setPage((p) => Math.min(p + 1, pages.length - 1))} disabled={page >= pages.length - 1}>
                ›
              </button>
            </span>
            <span>
              <button onClick={() => setZoom((z) => Math.max(0.25, z - 0.25))}>−</button> {Math.round(zoom * 100)}%{" "}
              <button onClick={() => setZoom((z) => Math.min(4, z + 0.25))}>+</button>
            </span>
            <button onClick={deleteSelected} disabled={!selectedId}>
              Xoá Vùng che
            </button>
            <span style={{ color: "#555" }}>
              {regions.length} Vùng che ({onPage.length} trên trang này)
            </span>
          </>
        )}
      </header>
      <main style={{ flex: 1, overflow: "auto", background: "#eee", padding: 16 }}>
        {info ? (
          <div style={{ width: "fit-content", margin: "0 auto" }}>
            <PageCanvas
              page={page}
              info={info}
              imageUrl={imageUrl}
              scale={scale}
              regions={onPage}
              selectedId={selectedId}
              onSelect={setSelectedId}
              onAdd={(r) => setRegions((rs) => [...rs, r])}
              onChange={(r) => setRegions((rs) => rs.map((x) => (x.id === r.id ? r : x)))}
            />
          </div>
        ) : (
          <p style={{ textAlign: "center", color: "#666" }}>
            Mở một Tài liệu PDF scan, kéo chuột trên trang để vẽ Vùng che, rồi xuất Bản đã che.
          </p>
        )}
      </main>
      <footer style={{ padding: "4px 8px", borderTop: "1px solid #ddd", fontSize: 13 }}>{status}</footer>
    </div>
  );
}
