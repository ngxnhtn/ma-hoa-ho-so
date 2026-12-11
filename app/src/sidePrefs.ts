// Lựa chọn của cột phải, lưu trên máy (localStorage) và dùng chung cho mọi tab:
// cách xếp danh sách Thực thể và bề rộng cột.
import { useSyncExternalStore } from "react";

/** Cách xếp danh sách Thực thể. */
export type EntitySort = "type" | "appearance" | "mentions";

export const ENTITY_SORTS: { id: EntitySort; name: string }[] = [
  { id: "type", name: "Theo Nhãn che" },
  { id: "appearance", name: "Theo thứ tự xuất hiện" },
  { id: "mentions", name: "Nhiều Lần nhắc nhất" },
];

const SORT_KEY = "xep-thuc-the";
const listeners = new Set<() => void>();

function loadSort(): EntitySort {
  const saved = localStorage.getItem(SORT_KEY);
  return ENTITY_SORTS.find((s) => s.id === saved)?.id ?? "type";
}

let sort = loadSort();

/** Cách xếp đang chọn; đổi ở một tab thì mọi tab đổi theo. */
export function useEntitySort(): [EntitySort, (s: EntitySort) => void] {
  const value = useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => sort,
  );
  return [value, setSort];
}

function setSort(s: EntitySort) {
  sort = s;
  localStorage.setItem(SORT_KEY, s);
  listeners.forEach((l) => l());
}

/** Bề rộng cột phải (px). */
export const SIDEBAR_MIN = 300;
const SIDEBAR_MAX = 640;
const SIDEBAR_DEFAULT = 360;
const WIDTH_KEY = "be-rong-cot-phai";

const clampWidth = (w: number) => Math.round(Math.min(Math.max(w, SIDEBAR_MIN), SIDEBAR_MAX));

export function sidebarWidth(): number {
  const saved = Number(localStorage.getItem(WIDTH_KEY));
  return saved ? clampWidth(saved) : SIDEBAR_DEFAULT;
}

/**
 * Đổi bề rộng cột của mọi tab (biến CSS `--sidebar-width`); `save`: nhớ cho lần
 * sau (khi thả chuột, không phải mỗi lần kéo).
 */
export function setSidebarWidth(width: number, save: boolean) {
  const w = clampWidth(width);
  document.documentElement.style.setProperty("--sidebar-width", `${w}px`);
  if (save) localStorage.setItem(WIDTH_KEY, String(w));
}

setSidebarWidth(sidebarWidth(), false);
