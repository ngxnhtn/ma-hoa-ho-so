// Phím bổ trợ trong gợi ý phím tắt, theo hệ điều hành.
export const IS_MAC = /Mac/.test(navigator.userAgent);
export const MOD_KEY = IS_MAC ? "⌘" : "Ctrl+";
export const SHIFT_KEY = IS_MAC ? "⇧" : "Shift";
/** Tên phím bổ trợ đứng một mình ("⌘" / "Ctrl"). */
export const MOD_NAME = IS_MAC ? "⌘" : "Ctrl";
