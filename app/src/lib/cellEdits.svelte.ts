import type { Cell, Row } from './gridView';
import type { EditInfo, RowEdit, TableEdits } from './types';

export interface EditBackend {
  /** Describes the result on screen. */
  describe(): Promise<EditInfo>;
  preview(edits: TableEdits): Promise<string[]>;
  save(edits: TableEdits): Promise<void>;
  /** Reads the result again after a save, so triggers and defaults show. */
  reload(): Promise<void>;
}

/** What double-clicking a cell should open. */
export type Opening = 'edit' | 'view' | 'choose-key';

/**
 * The unsaved cell edits of one query tab. Rows are matched by identity, so sorting keeps them.
 *
 * `if ((await edits.open(row, 1)) === 'edit') edits.set(row, 1, 'novo');`
 */
export class CellEdits {
  info = $state.raw<EditInfo | null>(null);
  /** Result positions the user picked to identify rows of a table without a key. */
  chosen = $state.raw<number[]>([]);
  pending = $state.raw<Map<Row, Map<number, Cell>>>(new Map());
  /** Statements waiting for the user's confirmation. */
  statements = $state.raw<string[] | null>(null);
  message = $state('');
  saving = $state(false);

  constructor(
    private readonly backend: EditBackend,
    private readonly onpending: (waiting: boolean) => void = () => {},
  ) {}

  get count(): number {
    return [...this.pending.values()].reduce((total, cells) => total + cells.size, 0);
  }

  /** A new run shows other rows: nothing about the previous ones still applies. */
  reset(): void {
    this.info = null;
    this.chosen = [];
    this.statements = null;
    this.message = '';
    this.setPending(new Map());
  }

  isDirty(row: Row, column: number): boolean {
    return this.pending.get(row)?.has(column) ?? false;
  }

  valueOf(row: Row, column: number): Cell {
    const cells = this.pending.get(row);
    return cells?.has(column) ? (cells.get(column) ?? null) : (row[column] ?? null);
  }

  async open(column: number): Promise<Opening> {
    try {
      this.info ??= await this.backend.describe();
    } catch (failure) {
      this.message = String(failure);
      return 'view';
    }
    const info = this.info;
    this.message = info.refusal ?? '';
    if (info.refusal !== null || !info.columns[column]?.editable) return 'view';
    if (!info.indexed_key && this.chosen.length === 0) return 'choose-key';
    return this.chosen.includes(column) ? 'view' : 'edit';
  }

  chooseKey(columns: number[]): void {
    this.chosen = columns;
  }

  set(row: Row, column: number, value: Cell): void {
    const next = new Map(this.pending);
    const cells = new Map(next.get(row));
    if (value === (row[column] ?? null)) cells.delete(column);
    else cells.set(column, value);
    if (cells.size) next.set(row, cells);
    else next.delete(row);
    this.statements = null;
    this.setPending(next);
  }

  discard(): void {
    this.statements = null;
    this.message = '';
    this.setPending(new Map());
  }

  tableEdits(): TableEdits {
    const info = this.info;
    if (!info) throw new Error('expected an open result to save, got none');
    const name = (column: number) => info.columns[column]?.name ?? '';
    const keys = info.indexed_key
      ? info.columns.flatMap((column, index) => (column.key ? [index] : []))
      : this.chosen;
    const rows: RowEdit[] = [...this.pending].map(([row, cells]) => ({
      key: keys.map((index) => ({ column: name(index), value: row[index] ?? null })),
      changes: [...cells].map(([index, value]) => ({
        column: name(index),
        old: row[index] ?? null,
        new: value,
      })),
    }));
    const { schema, table, indexed_key } = info;
    return { schema, table, indexed_key, rows };
  }

  async review(): Promise<void> {
    await this.attempt(async () => {
      this.statements = await this.backend.preview(this.tableEdits());
    });
  }

  /** On failure the pending edits stay, so the user can fix them. */
  async confirm(): Promise<void> {
    await this.attempt(async () => {
      this.statements = null;
      await this.backend.save(this.tableEdits());
      this.setPending(new Map());
      await this.backend.reload();
    });
  }

  private async attempt(step: () => Promise<void>): Promise<void> {
    if (this.saving) return;
    this.saving = true;
    this.message = '';
    try {
      await step();
    } catch (failure) {
      this.statements = null;
      this.message = String(failure);
    } finally {
      this.saving = false;
    }
  }

  private setPending(pending: Map<Row, Map<number, Cell>>): void {
    this.pending = pending;
    this.onpending(pending.size > 0);
  }
}
