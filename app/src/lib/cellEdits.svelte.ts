import type { Cell, Row } from './gridView';
import type { ColumnValue, EditInfo, RowEdit, TableEdits } from './types';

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
 * The unsaved changes of one result: edited cells, new rows and rows to delete. Rows are matched by
 * identity, so sorting keeps them.
 *
 * `if ((await edits.open(row, 1)) === 'edit') edits.set(row, 1, 'novo');`
 */
export class CellEdits {
  info = $state.raw<EditInfo | null>(null);
  /** Result positions the user picked to identify rows of a table without a key. */
  chosen = $state.raw<number[]>([]);
  /** Typed values per row; for a new row, the columns that will be inserted. */
  pending = $state.raw<Map<Row, Map<number, Cell>>>(new Map());
  /** New rows, newest first, as the grid shows them above the result. */
  added = $state.raw<Row[]>([]);
  removed = $state.raw<Set<Row>>(new Set());
  /** Rows inserted by the last save: the query or filter may not show them. */
  inserted = $state(0);
  /** Statements waiting for the user's confirmation. */
  statements = $state.raw<string[] | null>(null);
  message = $state('');
  saving = $state(false);

  constructor(
    private readonly backend: EditBackend,
    private readonly onpending: (waiting: boolean) => void = () => {},
  ) {}

  get count(): number {
    const cells = [...this.pending]
      .filter(([row]) => !this.isNew(row))
      .reduce((total, [, typed]) => total + typed.size, 0);
    return cells + this.added.length + this.removed.size;
  }

  /** A new run shows other rows: nothing about the previous ones still applies. */
  reset(): void {
    this.info = null;
    this.chosen = [];
    this.statements = null;
    this.message = '';
    this.inserted = 0;
    this.clear();
  }

  isNew(row: Row): boolean {
    return this.added.includes(row);
  }

  isRemoved(row: Row): boolean {
    return this.removed.has(row);
  }

  isDirty(row: Row, column: number): boolean {
    return this.pending.get(row)?.has(column) ?? false;
  }

  valueOf(row: Row, column: number): Cell {
    const cells = this.pending.get(row);
    return cells?.has(column) ? (cells.get(column) ?? null) : (row[column] ?? null);
  }

  async open(column: number, row?: Row): Promise<Opening> {
    const info = await this.describe();
    if (!info) return 'view';
    if (row && this.isNew(row)) return info.columns[column]?.insertable ? 'edit' : 'view';
    if (row && this.isRemoved(row)) return 'view';
    if (!info.columns[column]?.editable) return 'view';
    if (this.needsKey(info)) return 'choose-key';
    return this.chosen.includes(column) ? 'view' : 'edit';
  }

  /** Adds an empty row; false when the result cannot be edited. */
  async addRow(): Promise<boolean> {
    const info = await this.describe();
    if (info) this.insert(info, new Map());
    return info !== null;
  }

  /** A new row with the values of each of `rows`, leaving key columns to the server or the user. */
  async duplicate(rows: Row[]): Promise<void> {
    const info = await this.describe();
    if (!info) return;
    const keys = this.keyPositions(info);
    // Reversed, so the copies sit above the result in the order of their sources.
    for (const row of [...rows].reverse()) {
      const copied = info.columns.flatMap((column, index): [number, Cell][] => {
        const typed = !this.isNew(row) || this.isDirty(row, index);
        const wanted = column.insertable && !keys.includes(index) && typed;
        return wanted ? [[index, this.valueOf(row, index)]] : [];
      });
      this.insert(info, new Map(copied));
    }
  }

  /** Drops new rows and marks the others. 'choose-key' when rows cannot be told apart yet. */
  async remove(rows: Row[]): Promise<'done' | 'choose-key'> {
    const info = await this.describe();
    if (!info) return 'done';
    if (this.needsKey(info) && rows.some((row) => !this.isNew(row))) return 'choose-key';
    const pending = new Map(this.pending);
    const removed = new Set(this.removed);
    for (const row of rows) {
      pending.delete(row);
      if (!this.isNew(row)) removed.add(row);
    }
    this.added = this.added.filter((row) => !rows.includes(row));
    this.removed = removed;
    this.changed(pending);
    return 'done';
  }

  restore(rows: Row[]): void {
    this.removed = new Set([...this.removed].filter((row) => !rows.includes(row)));
    this.changed(this.pending);
  }

  chooseKey(columns: number[]): void {
    this.chosen = columns;
  }

  set(row: Row, column: number, value: Cell): void {
    const next = new Map(this.pending);
    const cells = new Map(next.get(row));
    // In a new row a typed NULL is a value: it replaces the column's default.
    if (!this.isNew(row) && value === (row[column] ?? null)) cells.delete(column);
    else cells.set(column, value);
    if (cells.size) next.set(row, cells);
    else next.delete(row);
    this.changed(next);
  }

  discard(): void {
    this.message = '';
    this.clear();
  }

  tableEdits(): TableEdits {
    const info = this.info;
    if (!info) throw new Error('expected an open result to save, got none');
    const name = (column: number) => info.columns[column]?.name ?? '';
    const keys = this.keyPositions(info);
    const shown = (row: Row, positions: number[]): ColumnValue[] =>
      positions.map((index) => ({ column: name(index), value: row[index] ?? null }));
    const rows: RowEdit[] = [...this.pending]
      .filter(([row]) => !this.isNew(row))
      .map(([row, cells]) => ({
        key: shown(row, keys),
        changes: [...cells].map(([index, value]) => ({
          column: name(index),
          old: row[index] ?? null,
          new: value,
        })),
      }));
    const inserts = this.added.map((row) =>
      [...(this.pending.get(row) ?? [])].map(([index, value]) => ({ column: name(index), value })),
    );
    const others = info.columns.flatMap((column, index) =>
      column.name !== null && !keys.includes(index) ? [index] : [],
    );
    const deletes = [...this.removed].map((row) => ({
      key: shown(row, keys),
      olds: shown(row, others),
    }));
    const { schema, table, indexed_key } = info;
    return { schema, table, indexed_key, rows, inserts, deletes };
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
      const edits = this.tableEdits();
      await this.backend.save(edits);
      this.clear();
      this.inserted = edits.inserts.length;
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

  /** Null, with the reason in `message`, when this result cannot be edited. */
  private async describe(): Promise<EditInfo | null> {
    try {
      this.info ??= await this.backend.describe();
    } catch (failure) {
      this.message = String(failure);
      return null;
    }
    this.message = this.info.refusal ?? '';
    return this.info.refusal === null ? this.info : null;
  }

  private needsKey(info: EditInfo): boolean {
    return !info.indexed_key && this.chosen.length === 0;
  }

  private keyPositions(info: EditInfo): number[] {
    if (!info.indexed_key) return this.chosen;
    return info.columns.flatMap((column, index) => (column.key ? [index] : []));
  }

  private insert(info: EditInfo, cells: Map<number, Cell>): void {
    const row: Row = info.columns.map(() => null);
    this.added = [row, ...this.added];
    this.changed(cells.size ? new Map(this.pending).set(row, cells) : this.pending);
  }

  private clear(): void {
    this.added = [];
    this.removed = new Set();
    this.changed(new Map());
  }

  /** Any change makes the statements under review stale. */
  private changed(pending: Map<Row, Map<number, Cell>>): void {
    this.statements = null;
    this.inserted = 0;
    this.pending = pending;
    this.onpending(this.count > 0);
  }
}
