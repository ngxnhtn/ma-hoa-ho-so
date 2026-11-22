// Trang xem thử giao diện với backend giả (chỉ dùng khi dev): `pnpm dev` rồi mở
// /preview.html. Không đóng gói vào app (Vite chỉ build index.html).
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { handle } from "./fakeBackend";
import "../styles.css";

mockWindows("main");
mockIPC((cmd, args) => handle(cmd, args as Record<string, unknown>), { shouldMockEvents: true });

// Nạp App sau khi đã giả lập Tauri.
const { App } = await import("../App");
createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
