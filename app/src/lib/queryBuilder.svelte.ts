// Spec 020: the state of the query builder window.
import type { ErBackend } from './er.svelte';
import {
  buildSelect,
  emptyDesign,
  type JoinPair,
  type OutputColumn,
  type QueryDesign,
} from './queryBuild';
import type { ErDiagram, ErTable } from './types';

/** The join the foreign keys suggest between `table` and any table already in the query. */
export function suggestJoin(diagram: ErDiagram, present: string[], table: string): JoinPair[] {
  for (const link of diagram.links.filter((entry) => entry.to_schema === diagram.schema)) {
    const outgoing = link.from_table === table && present.includes(link.to_table);
    const incoming = link.to_table === table && present.includes(link.from_table);
    if (!outgoing && !incoming) continue;
    const [mine, theirs] = outgoing
      ? [link.from_columns, link.to_columns]
      : [link.to_columns, link.from_columns];
    const other = outgoing ? link.to_table : link.from_table;
    return mine.map((column, at) => ({ other: { table: other, column: theirs[at]! }, column }));
  }
  return [];
}

export class QueryBuilder {
  diagram = $state<ErDiagram | null>(null);
  design = $state<QueryDesign>(emptyDesign(''));
  filter = $state('');
  error = $state('');

  constructor(private readonly backend: ErBackend) {}

  async load(): Promise<void> {
    this.error = '';
    try {
      this.diagram = await this.backend.load();
      this.design = emptyDesign(this.diagram.schema);
    } catch (failure) {
      this.error = String(failure);
    }
  }

  sql = $derived.by(() => buildSelect(this.design));

  /** Tables not yet in the query that match the filter. */
  get available(): ErTable[] {
    const chosen = new Set(this.design.tables.map((table) => table.name));
    const wanted = this.filter.trim().toLowerCase();
    return (this.diagram?.tables ?? []).filter(
      (table) => !chosen.has(table.name) && table.name.toLowerCase().includes(wanted),
    );
  }

  columnsOf(name: string): ErTable['columns'] {
    return this.diagram?.tables.find((table) => table.name === name)?.columns ?? [];
  }

  addTable(name: string): void {
    if (!this.diagram) return;
    const present = this.design.tables.map((table) => table.name);
    const on = suggestJoin(this.diagram, present, name);
    this.design.tables.push({ name, kind: 'inner', on });
  }

  /** Drops the table with what referred to it; the joins that used it are suggested again. */
  removeTable(name: string): void {
    const { design } = this;
    design.columns = design.columns.filter((column) => column.table !== name);
    design.conditions = design.conditions.filter((condition) => condition.table !== name);
    const kept = design.tables.filter((table) => table.name !== name);
    design.tables = kept.map((table, index) => {
      const broken = index === 0 || table.on.some((pair) => pair.other.table === name);
      if (!broken || !this.diagram) return table;
      const earlier = kept.slice(0, index).map((entry) => entry.name);
      return { ...table, on: suggestJoin(this.diagram, earlier, table.name) };
    });
  }

  selected(table: string, column: string): OutputColumn | undefined {
    return this.design.columns.find((entry) => entry.table === table && entry.column === column);
  }

  toggleColumn(table: string, column: string): void {
    const found = this.selected(table, column);
    if (!found) {
      this.design.columns.push({ table, column, aggregate: '', sort: '' });
      return;
    }
    this.design.columns = this.design.columns.filter((entry) => entry !== found);
  }

  /** Adds a join pair on the first column of each side, for the owner to adjust. */
  addPair(index: number): void {
    const joined = this.design.tables[index]!;
    const other = this.design.tables[0]!.name;
    const theirs = this.columnsOf(other)[0]?.name ?? '';
    const mine = this.columnsOf(joined.name)[0]?.name ?? '';
    joined.on.push({ other: { table: other, column: theirs }, column: mine });
  }

  addCondition(): void {
    const table = this.design.tables[0]?.name;
    if (!table) return;
    const column = this.columnsOf(table)[0]?.name ?? '';
    this.design.conditions.push({ table, column, operator: '=', value: '' });
  }
}
