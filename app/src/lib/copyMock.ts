// The demo (?demo) stand-in for the copy commands: three tables, one of them already in the target.
import type { CopiedTable, CopyPreview, CopyProgress, CopyRequest } from './types';

export const DEMO_COPY_TABLES = ['customers', 'orders', 'items', 'audit_log'];
const DEMO_ROWS: Record<string, number> = { customers: 1200, orders: 5400, items: 18000 };
const DEMO_EXISTING = ['items'];

export function demoCopyPreview(request: CopyRequest): CopyPreview {
  const tables = request.choices.map((choice) => ({
    ...choice,
    conflict: DEMO_EXISTING.includes(choice.target),
    rows: DEMO_ROWS[choice.source] ?? 40,
  }));
  const creates = tables.filter((table) => !table.conflict);
  const sql = [
    `SET search_path TO "${request.target.schema}";`,
    ...creates.map((table) => `CREATE TABLE "${request.target.schema}"."${table.target}" (…);`),
    request.options.include_data ? '-- The rows of each table are copied here.' : '',
  ]
    .filter(Boolean)
    .join('\n');
  const notes = tables
    .filter((table) => table.conflict)
    .map(
      (table) =>
        `${table.target} already exists in ${request.target.schema}: skipped, not changed.`,
    );
  return { tables, sql, notes };
}

/** Walks through the copied tables so the progress bar can be seen. */
export async function demoCopyRun(
  request: CopyRequest,
  onProgress: (step: CopyProgress) => void,
): Promise<CopiedTable[]> {
  const copied: CopiedTable[] = [];
  for (const table of demoCopyPreview(request).tables.filter((entry) => !entry.conflict)) {
    onProgress({ table: table.target, done: Math.round(table.rows / 2), total: table.rows });
    await new Promise((resolve) => setTimeout(resolve, 600));
    copied.push({ table: table.target, rows: table.rows });
  }
  return copied;
}
