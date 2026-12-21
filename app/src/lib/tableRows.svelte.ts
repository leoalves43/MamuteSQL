import { ResultFiltering } from './resultFiltering.svelte';
import { emptyFilter } from './resultFilter';
import type { QueryOutcome, ResultFilter, ResultSet, TableDataSql } from './types';

/** Rows on screen; the statement reads one more to know whether there are others. */
export const DATA_ROWS = 1000;

export interface TableDataBackend {
  statement(filter: ResultFilter): Promise<TableDataSql>;
  run(sql: string): Promise<QueryOutcome>;
}

function page(outcome: QueryOutcome): ResultSet {
  const set = outcome.sets[0];
  if (!set) throw new Error('expected one result set from the table, got none');
  if (set.rows.length <= DATA_ROWS) return set;
  return { ...set, rows: set.rows.slice(0, DATA_ROWS), truncated: true };
}

/**
 * The "Data" view of one table: the newest rows, filtered on the server.
 *
 * `const data = new TableData(backend); await data.load();`
 */
export class TableData {
  result = $state.raw<ResultSet | null>(null);
  error = $state('');
  loading = $state(false);
  /** The unfiltered statement: what cell editing describes. */
  sql = '';
  readonly filtering: ResultFiltering;

  constructor(
    private readonly backend: TableDataBackend,
    release?: () => Promise<boolean>,
  ) {
    this.filtering = new ResultFiltering(async (filter) => {
      const set = page(await this.read(filter));
      return { sets: [set], elapsed_ms: 0 };
    }, release);
  }

  /** Reads again under the applied filter. */
  async load(): Promise<void> {
    this.loading = true;
    this.error = '';
    try {
      this.sql = (await this.backend.statement(emptyFilter())).shown;
      this.result = page(await this.backend.run(this.sql));
      await this.filtering.apply(this.filtering.applied);
    } catch (failure) {
      this.result = null;
      this.error = String(failure);
    } finally {
      this.loading = false;
    }
  }

  /** Every row that matches the applied filter, for export. */
  async exportSql(): Promise<string> {
    return (await this.backend.statement(this.filtering.applied)).all;
  }

  private async read(filter: ResultFilter): Promise<QueryOutcome> {
    return this.backend.run((await this.backend.statement(filter)).shown);
  }
}
