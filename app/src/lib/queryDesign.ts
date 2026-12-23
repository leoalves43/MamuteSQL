// Spec 022: what the visual builder describes. A query holds further queries (UNION parts and
// subqueries), so every list the window edits belongs to one QueryDesign.

export type Aggregate = '' | 'count' | 'sum' | 'avg' | 'min' | 'max';
export type SortOrder = '' | 'asc' | 'desc';
export type JoinKind = 'inner' | 'left' | 'right' | 'full';
export type ColumnFunction =
  | ''
  | 'lower'
  | 'upper'
  | 'trim'
  | 'length'
  | 'round'
  | 'year'
  | 'month'
  | 'day'
  | 'date'
  | 'coalesce';

export const AGGREGATES: Aggregate[] = ['', 'count', 'sum', 'avg', 'min', 'max'];
export const JOIN_KINDS: JoinKind[] = ['inner', 'left', 'right', 'full'];
export const COLUMN_FUNCTIONS: ColumnFunction[] = [
  '',
  'lower',
  'upper',
  'trim',
  'length',
  'round',
  'year',
  'month',
  'day',
  'date',
  'coalesce',
];
export const COMPARISONS = ['=', '<>', '<', '<=', '>', '>=', 'LIKE', 'ILIKE'] as const;
export const OPERATORS = [
  ...COMPARISONS,
  'IS NULL',
  'IS NOT NULL',
  'IN',
  'NOT IN',
  'EXISTS',
  'NOT EXISTS',
] as const;
export type Operator = (typeof OPERATORS)[number];

/** `table` is the name the source has in the query (its alias). */
export interface ColumnRef {
  table: string;
  column: string;
}

/** `other` (a source already in the query) equals `column` of the joined one. */
export interface JoinPair {
  other: ColumnRef;
  column: string;
}

export interface QuerySource {
  /** Empty for a subquery. */
  schema: string;
  name: string;
  alias: string;
  /** Ignored for the first source, which is the FROM. */
  kind: JoinKind;
  on: JoinPair[];
  sub?: QueryDesign;
}

export interface OutputColumn extends ColumnRef {
  aggregate: Aggregate;
  sort: SortOrder;
  func?: ColumnFunction;
  /** The value `coalesce` shows for an empty column. */
  fallback?: string;
}

export interface Condition extends ColumnRef {
  operator: Operator;
  value: string;
  /** Compares with a subquery instead of `value`. */
  sub?: QueryDesign;
  /** Compares with a column of the query around this one. */
  outer?: ColumnRef;
}

/** A condition on a total: `count(table.column) > value`. */
export interface TotalCondition extends ColumnRef {
  aggregate: Exclude<Aggregate, ''>;
  operator: (typeof COMPARISONS)[number];
  value: string;
}

export interface UnionPart {
  all: boolean;
  design: QueryDesign;
}

export interface QueryDesign {
  /** The schema new tables come from. */
  schema: string;
  tables: QuerySource[];
  columns: OutputColumn[];
  conditions: Condition[];
  having: TotalCondition[];
  unions: UnionPart[];
  matchAny: boolean;
  distinct: boolean;
  limit: number | null;
}

/** The main query starts limited; parts and subqueries do not. `emptyDesign('public')` */
export const emptyDesign = (schema: string, limit: number | null = 100): QueryDesign => ({
  schema,
  tables: [],
  columns: [],
  conditions: [],
  having: [],
  unions: [],
  matchAny: false,
  distinct: false,
  limit,
});

export const needsSubquery = (operator: Operator) =>
  operator.endsWith('IN') || operator.endsWith('EXISTS');

/** The name each ticked column has in the result, in order. */
export function resultNames(columns: OutputColumn[]): string[] {
  return columns.map((column) => {
    const repeated = columns.filter((other) => other.column === column.column).length > 1;
    const base = repeated ? `${column.table}_${column.column}` : column.column;
    const applied = column.aggregate || column.func;
    return applied ? `${applied}_${base}` : base;
  });
}

/** `alias`, or `alias_2`, `alias_3`… when taken. `freeAlias('a', ['a'])` is `'a_2'`. */
export function freeAlias(wanted: string, taken: string[]): string {
  if (!taken.includes(wanted)) return wanted;
  let number = 2;
  while (taken.includes(`${wanted}_${number}`)) number += 1;
  return `${wanted}_${number}`;
}

/** Every query inside `design`, itself included. */
export function queriesIn(design: QueryDesign): QueryDesign[] {
  const inner = [
    ...design.tables.map((source) => source.sub),
    ...design.conditions.map((condition) => condition.sub),
    ...design.unions.map((part) => part.design),
  ].filter((query): query is QueryDesign => query !== undefined);
  return [design, ...inner.flatMap(queriesIn)];
}
