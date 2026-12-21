// Texts of the query tab's status bar (spec 011).
import { t } from './i18n/index.svelte';
import type { ResultSet } from './types';

/** Whole seconds while something runs: `formatElapsed(65000) // "1 min 05 s"`. */
export function formatElapsed(ms: number): string {
  const seconds = Math.floor(ms / 1000);
  if (seconds < 60) return `${seconds} s`;
  return `${Math.floor(seconds / 60)} min ${String(seconds % 60).padStart(2, '0')} s`;
}

/** Rows returned, or rows changed when the statement returns none. */
export function describeCount(set: ResultSet): string {
  return set.columns.length
    ? t('q.rows', { count: set.rows.length })
    : t('q.affected', { count: set.rows_affected });
}

export interface FinishedRun {
  elapsedMs: number;
  set: ResultSet;
  exported: { rows: number; path: string } | null;
}

export function describeRun({ elapsedMs, set, exported }: FinishedRun): string {
  const parts = [`${elapsedMs} ms`, describeCount(set)];
  if (set.truncated) parts.push(t('q.truncated', { count: set.rows.length }));
  if (exported) parts.push(t('q.exported', exported));
  return parts.join(' · ');
}
