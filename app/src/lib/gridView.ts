export type Cell = string | null;
export type Row = Cell[];
export type SortDirection = 'asc' | 'desc';

export interface SortState {
  column: number;
  direction: SortDirection;
}

/** Next header-click state: none -> asc -> desc -> none; a different column restarts at asc. */
export function nextSort(current: SortState | null, column: number): SortState | null {
  if (current === null || current.column !== column) return { column, direction: 'asc' };
  if (current.direction === 'asc') return { column, direction: 'desc' };
  return null;
}

function compareCells(left: Cell, right: Cell): number {
  const leftNumber = left === null ? NaN : Number(left);
  const rightNumber = right === null ? NaN : Number(right);
  if (!Number.isNaN(leftNumber) && !Number.isNaN(rightNumber)) return leftNumber - rightNumber;
  return (left ?? '').localeCompare(right ?? '');
}

/** Returns a sorted copy; NULLs always sort last regardless of direction. */
export function sortRows(rows: Row[], sort: SortState | null): Row[] {
  if (sort === null) return rows;
  const sign = sort.direction === 'asc' ? 1 : -1;
  return [...rows].sort((a, b) => {
    const left = a[sort.column] ?? null;
    const right = b[sort.column] ?? null;
    if (left === null || right === null) return Number(left === null) - Number(right === null);
    return sign * compareCells(left, right);
  });
}

/** Rows where any cell contains `text` (case-insensitive); blank text keeps everything. */
export function filterRows(rows: Row[], text: string): Row[] {
  const needle = text.trim().toLowerCase();
  if (needle === '') return rows;
  return rows.filter((row) =>
    row.some((cell) => cell !== null && cell.toLowerCase().includes(needle)),
  );
}
