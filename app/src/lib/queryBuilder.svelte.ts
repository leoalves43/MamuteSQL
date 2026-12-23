// Specs 020 and 022: the state of the query builder window. One query of the tree is edited at a
// time; `path` says how the owner got there from the main one.
import { buildSelect } from './queryBuild';
import {
  emptyDesign,
  freeAlias,
  needsSubquery,
  queriesIn,
  resultNames,
  type Condition,
  type Operator,
  type OutputColumn,
  type QueryDesign,
  type QuerySource,
} from './queryDesign';
import { suggestJoin, type Catalogs } from './queryJoins';
import type { ErColumn, ErDiagram, ErTable } from './types';

export interface QueryCatalog {
  schemas(): Promise<string[]>;
  load(schema: string): Promise<ErDiagram>;
}

export type StepKind = 'from' | 'condition' | 'union';

export interface Step {
  kind: StepKind;
  label: string;
  design: QueryDesign;
}

export type Comparand = 'value' | 'subquery' | 'outer';

export class QueryBuilder {
  catalogs = $state<Catalogs>({});
  schemas = $state<string[]>([]);
  /** The schema whose tables are listed. */
  browsing = $state('');
  root = $state<QueryDesign>(emptyDesign(''));
  path = $state<Step[]>([]);
  filter = $state('');
  error = $state('');

  constructor(
    private readonly backend: QueryCatalog,
    private readonly initial: string,
  ) {}

  async load(): Promise<void> {
    await this.browse(this.initial);
    this.root = emptyDesign(this.initial);
    this.path = [];
    this.schemas = await this.backend.schemas().catch(() => [this.initial]);
  }

  /** Lists the tables of `schema`, reading it the first time. */
  async browse(schema: string): Promise<void> {
    this.error = '';
    try {
      this.catalogs[schema] ??= await this.backend.load(schema);
      this.browsing = schema;
    } catch (failure) {
      this.error = String(failure);
    }
  }

  sql = $derived.by(() => buildSelect(this.root));

  /** The query being edited. */
  get design(): QueryDesign {
    return this.path.at(-1)?.design ?? this.root;
  }

  get step(): StepKind | null {
    return this.path.at(-1)?.kind ?? null;
  }

  /** The sources a condition here may compare with: those of the query around a subquery. */
  get outerSources(): QuerySource[] {
    if (this.step !== 'condition') return [];
    return (this.path.at(-2)?.design ?? this.root).tables;
  }

  get available(): ErTable[] {
    const wanted = this.filter.trim().toLowerCase();
    const tables = this.catalogs[this.browsing]?.tables ?? [];
    return tables.filter((table) => table.name.toLowerCase().includes(wanted));
  }

  open(kind: StepKind, label: string, design: QueryDesign): void {
    this.path.push({ kind, label, design });
  }

  /** Back to the main query (0) or to one of the steps on the way. */
  back(depth: number): void {
    this.path = this.path.slice(0, depth);
  }

  columnsOf(alias: string): ErColumn[] {
    const sources = [...this.design.tables, ...this.outerSources];
    const source = sources.find((entry) => entry.alias === alias);
    return source ? this.columnsOfSource(source) : [];
  }

  /** A subquery offers what it selects; with nothing ticked, every column of its sources. */
  private columnsOfSource(source: QuerySource): ErColumn[] {
    const { sub } = source;
    if (!sub) {
      const tables = this.catalogs[source.schema]?.tables ?? [];
      return tables.find((table) => table.name === source.name)?.columns ?? [];
    }
    if (sub.columns.length === 0) {
      return sub.tables.flatMap((entry) => this.columnsOfSource(entry));
    }
    return resultNames(sub.columns).map((name) => ({
      name,
      type_name: '',
      primary_key: false,
      foreign_key: false,
    }));
  }

  private takenAliases(): string[] {
    const chain = [this.root, ...this.path.map((step) => step.design)];
    return chain.flatMap((design) => design.tables.map((source) => source.alias));
  }

  addTable(name: string): void {
    const alias = freeAlias(name, this.takenAliases());
    const source: QuerySource = { schema: this.browsing, name, alias, kind: 'inner', on: [] };
    source.on = suggestJoin(this.catalogs, this.design.tables, source);
    this.design.tables.push(source);
  }

  /** Adds a subquery as a source and opens it for editing. */
  addSubquery(): void {
    const alias = freeAlias('sub', this.takenAliases());
    const sub = emptyDesign(this.browsing, null);
    this.design.tables.push({ schema: '', name: '', alias, kind: 'inner', on: [], sub });
    this.open('from', alias, this.design.tables.at(-1)!.sub!);
  }

  /** Drops the source with what referred to it; the joins that used it are suggested again. */
  removeTable(alias: string): void {
    const { design } = this;
    design.columns = design.columns.filter((column) => column.table !== alias);
    design.conditions = design.conditions.filter((condition) => condition.table !== alias);
    design.having = design.having.filter((total) => total.table !== alias);
    const kept = design.tables.filter((source) => source.alias !== alias);
    design.tables = kept.map((source, index) => {
      const broken = index === 0 || source.on.some((pair) => pair.other.table === alias);
      if (!broken) return source;
      return { ...source, on: suggestJoin(this.catalogs, kept.slice(0, index), source) };
    });
  }

  /** Renames a source and everything that points at it, including inner queries. */
  rename(source: QuerySource, wanted: string): void {
    const old = source.alias;
    const others = this.takenAliases().filter((alias) => alias !== old);
    const alias = freeAlias(wanted.trim() || old, others);
    const { design } = this;
    const refs = [
      ...design.tables.flatMap((entry) => entry.on.map((pair) => pair.other)),
      ...design.columns,
      ...design.conditions,
      ...design.having,
      ...queriesIn(design).flatMap((query) => query.conditions.flatMap((c) => c.outer ?? [])),
    ];
    for (const ref of refs) if (ref.table === old) ref.table = alias;
    source.alias = alias;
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
    const other = this.design.tables[0]!.alias;
    const theirs = this.columnsOf(other)[0]?.name ?? '';
    const mine = this.columnsOf(joined.alias)[0]?.name ?? '';
    joined.on.push({ other: { table: other, column: theirs }, column: mine });
  }

  /** The first column of the first source, the starting point of a new line. */
  private firstColumn(): { table: string; column: string } | null {
    const table = this.design.tables[0]?.alias;
    return table ? { table, column: this.columnsOf(table)[0]?.name ?? '' } : null;
  }

  addCondition(): void {
    const first = this.firstColumn();
    if (first) this.design.conditions.push({ ...first, operator: '=', value: '' });
  }

  addTotal(): void {
    const first = this.firstColumn();
    if (first) this.design.having.push({ ...first, aggregate: 'count', operator: '>', value: '' });
  }

  setOperator(condition: Condition, operator: Operator): void {
    const had = needsSubquery(condition.operator);
    condition.operator = operator;
    if (needsSubquery(operator)) this.compareWith(condition, 'subquery');
    else if (had || operator.startsWith('IS')) this.compareWith(condition, 'value');
  }

  compareWith(condition: Condition, comparand: Comparand): void {
    condition.sub =
      comparand === 'subquery' ? (condition.sub ?? emptyDesign(this.browsing, null)) : undefined;
    const source = this.outerSources[0];
    condition.outer =
      comparand === 'outer' && source
        ? { table: source.alias, column: this.columnsOf(source.alias)[0]?.name ?? '' }
        : undefined;
  }

  addUnion(): void {
    this.root.unions.push({ all: false, design: emptyDesign(this.browsing, null) });
    this.open('union', String(this.root.unions.length + 1), this.root.unions.at(-1)!.design);
  }

  /** A part must show as many columns as the main query; unknown while either shows all. */
  mismatched(part: QueryDesign): boolean {
    const [main, mine] = [this.root.columns.length, part.columns.length];
    return part.tables.length > 0 && main !== mine;
  }
}
