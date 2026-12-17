import type { Cell, Row } from './gridView';
import type { ColumnFilter, ResultFilter } from './types';

export const emptyFilter = (): ResultFilter => ({ condition: '', columns: [] });

export function isEmptyFilter(filter: ResultFilter): boolean {
  return filter.condition.trim() === '' && filter.columns.length === 0;
}

export function columnFilterOf(filter: ResultFilter, column: string): ColumnFilter | undefined {
  return filter.columns.find((entry) => entry.column === column);
}

/** Replaces the funnel of one column; `null` removes it. */
export function withColumnFilter(
  filter: ResultFilter,
  column: string,
  next: ColumnFilter | null,
): ResultFilter {
  const others = filter.columns.filter((entry) => entry.column !== column);
  return { ...filter, columns: next ? [...others, next] : others };
}

export interface DistinctValues {
  values: string[];
  hasNull: boolean;
  /** True when more values exist than `limit`. */
  cut: boolean;
}

/** The funnel list of one column: sorted as numbers when they are numbers. */
export function distinctValues(rows: Row[], column: number, limit = 1000): DistinctValues {
  const seen = new Set<Cell>(rows.map((row) => row[column] ?? null));
  const hasNull = seen.delete(null);
  const values = ([...seen] as string[]).sort((a, b) =>
    a.localeCompare(b, undefined, { numeric: true }),
  );
  return { values: values.slice(0, limit), hasNull, cut: values.length > limit };
}
