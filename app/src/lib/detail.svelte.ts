// Spec 018: the state of the master-detail panel. One selected row of the table fills one tab per
// foreign key that points at the table (children) and one line per key the table points out with
// (parents).
import type { ResultSet, TableLink } from './types';

export interface DetailBackend {
  links(): Promise<TableLink[]>;
  /** The condition that finds the rows `values` point at; null when a value is null. */
  condition(
    columns: string[],
    values: (string | null)[],
    nullsMatch: boolean,
  ): Promise<string | null>;
  count(schema: string, table: string, condition: string): Promise<number>;
  rows(schema: string, table: string, condition: string): Promise<ResultSet>;
  /** Cancels the counts and searches still running; nobody will read their answers. */
  abandon(): void;
}

/** A selected row as the grid hands it over. */
export interface SelectedRow {
  columns: string[];
  values: (string | null)[];
}

export type ChildState =
  { kind: 'empty' } | { kind: 'null' } | { kind: 'counted'; condition: string; count: number };

export interface ParentLine {
  link: TableLink;
  /** What the row's key columns hold, as text for the line. */
  shown: string;
  /** Opens the parent on that row; null when the key is null. */
  condition: string | null;
}

/** The tab label: the child table, plus its columns when two keys come from the same table. */
export function childLabel(link: TableLink, all: TableLink[]): string {
  const siblings = all.filter((other) => other.child_table === link.child_table);
  return siblings.length > 1
    ? `${link.child_table} (${link.child_columns.join(', ')})`
    : link.child_table;
}

function valuesOf(row: SelectedRow, columns: string[]): (string | null)[] | null {
  const positions = columns.map((column) => row.columns.indexOf(column));
  return positions.includes(-1) ? null : positions.map((at) => row.values[at] ?? null);
}

export class MasterDetail {
  children = $state.raw<TableLink[]>([]);
  parents = $state.raw<TableLink[]>([]);
  states = $state.raw<Record<string, ChildState>>({});
  parentLines = $state.raw<ParentLine[]>([]);
  active = $state('');
  rows = $state.raw<ResultSet | null>(null);
  loadingRows = $state(false);
  error = $state('');
  hasSelection = $state(false);
  private selected: SelectedRow | null = null;
  /** A closed panel remembers the row but asks the server nothing (spec 023). */
  private shown = false;
  /** The turn whose child counts are still being made. */
  private counting = 0;
  /** Bumped by every selection and tab change, so an older answer is dropped on arrival. */
  private turn = 0;

  constructor(private readonly backend: DetailBackend) {}

  /** Whether the toolbar offers the panel at all (AC140). */
  get available(): boolean {
    return this.children.length > 0;
  }

  async load(): Promise<void> {
    try {
      const links = await this.backend.links();
      this.children = links.filter((link) => link.direction === 'incoming');
      this.parents = links.filter((link) => link.direction === 'outgoing');
      this.active = this.children[0]?.name ?? '';
    } catch (failure) {
      this.error = String(failure);
    }
  }

  async select(row: SelectedRow | null): Promise<void> {
    this.selected = row;
    this.hasSelection = row !== null;
    await this.reload();
  }

  /** Opening the panel asks for the selected row; closing it cancels what is running. */
  async setShown(shown: boolean): Promise<void> {
    this.shown = shown;
    await this.reload();
  }

  async activate(name: string): Promise<void> {
    this.active = name;
    // The counts serve every tab: let them finish, they show the active one when done.
    if (this.counting === this.turn) return;
    this.backend.abandon();
    await this.showRows(++this.turn);
  }

  private async reload(): Promise<void> {
    const turn = ++this.turn;
    this.backend.abandon();
    this.error = '';
    this.rows = null;
    this.loadingRows = false;
    const row = this.selected;
    if (!row || !this.shown) return this.clear();
    this.counting = turn;
    try {
      const [states, lines] = await Promise.all([
        this.countChildren(row, turn),
        this.lookParents(row),
      ]);
      if (turn !== this.turn) return;
      this.states = states;
      this.parentLines = lines;
      this.counting = 0;
      await this.showRows(turn);
    } catch (failure) {
      if (turn === this.turn) this.error = String(failure);
    }
  }

  private clear(): void {
    this.states = {};
    this.parentLines = [];
  }

  private async countChildren(row: SelectedRow, turn: number): Promise<Record<string, ChildState>> {
    const found: Record<string, ChildState> = {};
    for (const link of this.children) {
      const values = valuesOf(row, link.parent_columns);
      const condition = values && (await this.backend.condition(link.child_columns, values, false));
      if (turn !== this.turn) break;
      if (!condition) {
        found[link.name] = { kind: values ? 'null' : 'empty' };
        continue;
      }
      const count = await this.backend.count(link.child_schema, link.child_table, condition);
      found[link.name] = { kind: 'counted', condition, count };
    }
    return found;
  }

  private async lookParents(row: SelectedRow): Promise<ParentLine[]> {
    const lines: ParentLine[] = [];
    for (const link of this.parents) {
      const values = valuesOf(row, link.child_columns);
      if (!values) continue;
      const condition = await this.backend.condition(link.parent_columns, values, false);
      lines.push({ link, shown: values.map((value) => value ?? 'NULL').join(', '), condition });
    }
    return lines;
  }

  private async showRows(turn: number): Promise<void> {
    const state = this.states[this.active];
    const link = this.children.find((child) => child.name === this.active);
    this.rows = null;
    this.loadingRows = false;
    if (!link || state?.kind !== 'counted' || state.count === 0) return;
    this.loadingRows = true;
    try {
      const rows = await this.backend.rows(link.child_schema, link.child_table, state.condition);
      if (turn === this.turn) this.rows = rows;
    } catch (failure) {
      if (turn === this.turn) this.error = String(failure);
    } finally {
      if (turn === this.turn) this.loadingRows = false;
    }
  }

  /** The filter that opens a child table on one row of the grid: every column, nulls as IS NULL. */
  pinRow(columns: string[], values: (string | null)[]): Promise<string | null> {
    return this.backend.condition(columns, values, true);
  }
}
