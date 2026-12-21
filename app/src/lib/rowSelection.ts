import type { Row } from './gridView';

export interface Selection {
  rows: ReadonlySet<Row>;
  /** Where a Shift click starts from. */
  anchor: Row | null;
}

export const noSelection: Selection = { rows: new Set(), anchor: null };

/**
 * The selection after a click on a row number: Ctrl toggles one row, Shift takes the range from the
 * anchor, a plain click takes one row (or clears it when it was the only one).
 *
 * `selection = selectRow(selection, shownRows, row, { ctrl: event.ctrlKey, shift: event.shiftKey });`
 */
export function selectRow(
  current: Selection,
  shown: Row[],
  clicked: Row,
  keys: { ctrl: boolean; shift: boolean },
): Selection {
  const from = current.anchor ? shown.indexOf(current.anchor) : -1;
  if (keys.shift && from >= 0) {
    const to = shown.indexOf(clicked);
    const range = shown.slice(Math.min(from, to), Math.max(from, to) + 1);
    return { rows: new Set(range), anchor: current.anchor };
  }
  if (keys.ctrl) {
    const rows = new Set(current.rows);
    if (!rows.delete(clicked)) rows.add(clicked);
    return { rows, anchor: clicked };
  }
  const only = current.rows.size === 1 && current.rows.has(clicked);
  return only ? noSelection : { rows: new Set([clicked]), anchor: clicked };
}
