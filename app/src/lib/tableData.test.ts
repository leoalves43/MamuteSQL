import { describe, expect, it } from 'vitest';
import { emptyFilter, isEmptyFilter } from './resultFilter';
import { DATA_ROWS, TableData, type TableDataBackend } from './tableData.svelte';
import type { QueryOutcome, ResultFilter } from './types';

class FakeTableBackend implements TableDataBackend {
  ran: string[] = [];
  rows = DATA_ROWS + 1;
  failure = '';
  async statement(filter: ResultFilter) {
    const where = isEmptyFilter(filter) ? '' : ` where ${filter.condition}`;
    return { shown: `shown${where}`, all: `all${where}` };
  }
  async run(sql: string): Promise<QueryOutcome> {
    if (this.failure) throw this.failure;
    this.ran.push(sql);
    const rows = Array.from({ length: this.rows }, (_, n) => [String(n)]);
    return {
      sets: [{ columns: ['n'], rows, rows_affected: rows.length, truncated: false }],
      elapsed_ms: 1,
    };
  }
}

describe('TableData', () => {
  it('shows 1000 rows and says there are more only when there are', async () => {
    const backend = new FakeTableBackend();
    const data = new TableData(backend);
    await data.load();
    expect([data.result?.rows.length, data.result?.truncated]).toEqual([DATA_ROWS, true]);
    backend.rows = 2;
    await data.load();
    expect([data.result?.rows.length, data.result?.truncated]).toEqual([2, false]);
  });

  it('keeps the applied filter on reload and exports without the row limit', async () => {
    const backend = new FakeTableBackend();
    const data = new TableData(backend);
    await data.load();
    await data.filtering.apply({ ...emptyFilter(), condition: 'n = 1' });
    await data.load();
    expect(backend.ran.at(-1)).toBe('shown where n = 1');
    expect(await data.exportSql()).toBe('all where n = 1');
    expect(data.sql).toBe('shown');
  });

  it('keeps the server message of a failed read', async () => {
    const backend = new FakeTableBackend();
    backend.failure = 'permission denied';
    const data = new TableData(backend);
    await data.load();
    expect([data.error, data.result, data.loading]).toEqual(['permission denied', null, false]);
  });
});
