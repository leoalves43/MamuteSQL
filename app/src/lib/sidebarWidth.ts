// Spec 013, AC93: how wide the left sidebar is, within limits, remembered between runs.
export const SIDEBAR_KEY = 'mamutesql.sidebarWidth';
export const DEFAULT_WIDTH = 280;
const MIN_WIDTH = 200;

/** At least 200px and at most half the window: `clampWidth(900, 1000) // 500`. */
export function clampWidth(width: number, windowWidth: number): number {
  const max = Math.max(MIN_WIDTH, Math.floor(windowWidth / 2));
  return Math.min(max, Math.max(MIN_WIDTH, Math.round(width)));
}

export function loadWidth(store: Pick<Storage, 'getItem'>, windowWidth: number): number {
  const saved = Number(store.getItem(SIDEBAR_KEY));
  return clampWidth(saved > 0 ? saved : DEFAULT_WIDTH, windowWidth);
}

export function saveWidth(store: Pick<Storage, 'setItem'>, width: number): void {
  store.setItem(SIDEBAR_KEY, String(width));
}
