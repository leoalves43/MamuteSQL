// Spec 020: the SELECT the visual builder describes. Pure: no window, no server.

export type Aggregate = '' | 'count' | 'sum' | 'avg' | 'min' | 'max';
export type SortOrder = '' | 'asc' | 'desc';
export type JoinKind = 'inner' | 'left';

export const AGGREGATES: Aggregate[] = ['', 'count', 'sum', 'avg', 'min', 'max'];
export const OPERATORS = [
  '=',
  '<>',
  '<',
  '<=',
  '>',
  '>=',
  'LIKE',
  'ILIKE',
  'IS NULL',
  'IS NOT NULL',
] as const;
export type Operator = (typeof OPERATORS)[number];

export interface ColumnRef {
  table: string;
  column: string;
}

/** `other` (a table already in the query) equals `column` of the joined table. */
export interface JoinPair {
  other: ColumnRef;
  column: string;
}

export interface JoinedTable {
  name: string;
  /** Ignored for the first table, which is the FROM. */
  kind: JoinKind;
  on: JoinPair[];
}

export interface OutputColumn extends ColumnRef {
  aggregate: Aggregate;
  sort: SortOrder;
}

export interface Condition extends ColumnRef {
  operator: Operator;
  value: string;
}

export interface QueryDesign {
  schema: string;
  tables: JoinedTable[];
  columns: OutputColumn[];
  conditions: Condition[];
  matchAny: boolean;
  distinct: boolean;
  limit: number | null;
}

export const emptyDesign = (schema: string): QueryDesign => ({
  schema,
  tables: [],
  columns: [],
  conditions: [],
  matchAny: false,
  distinct: false,
  limit: 100,
});

export const quoteName = (name: string) => `"${name.replaceAll('"', '""')}"`;

const reference = ({ table, column }: ColumnRef) => `${quoteName(table)}.${quoteName(column)}`;

/** A `:name` stays a parameter; anything else is a string the server coerces to the column type. */
export function conditionValue(value: string): string {
  if (/^:[A-Za-z_]\w*$/.test(value)) return value;
  const doubled = value.replaceAll("'", "''");
  return value.includes('\\') ? `E'${doubled.replaceAll('\\', '\\\\')}'` : `'${doubled}'`;
}

const needsValue = (operator: Operator) => !operator.startsWith('IS');

const expression = (column: OutputColumn) =>
  column.aggregate ? `${column.aggregate}(${reference(column)})` : reference(column);

/** Names the result columns that would otherwise repeat or be anonymous. */
function selectItem(column: OutputColumn, all: OutputColumn[]): string {
  const repeated = all.filter((other) => other.column === column.column).length > 1;
  const base = repeated ? `${column.table}_${column.column}` : column.column;
  if (column.aggregate) {
    return `${expression(column)} AS ${quoteName(`${column.aggregate}_${base}`)}`;
  }
  return repeated ? `${expression(column)} AS ${quoteName(base)}` : expression(column);
}

function fromLine(design: QueryDesign, table: JoinedTable, index: number): string {
  const name = `${quoteName(design.schema)}.${quoteName(table.name)}`;
  if (index === 0) return `FROM ${name}`;
  if (table.on.length === 0) return `CROSS JOIN ${name}`;
  const pairs = table.on.map(
    (pair) => `${reference(pair.other)} = ${reference({ table: table.name, column: pair.column })}`,
  );
  return `${table.kind === 'left' ? 'LEFT JOIN' : 'JOIN'} ${name} ON ${pairs.join(' AND ')}`;
}

/** A condition still missing its value is left out rather than compared with ''. */
function whereClause(design: QueryDesign): string[] {
  const written = design.conditions
    .filter((condition) => !needsValue(condition.operator) || condition.value !== '')
    .map((condition) => {
      const left = `${reference(condition)} ${condition.operator}`;
      return needsValue(condition.operator) ? `${left} ${conditionValue(condition.value)}` : left;
    });
  if (written.length === 0) return [];
  return [`WHERE ${written.join(design.matchAny ? '\n   OR ' : '\n  AND ')}`];
}

function groupClause(columns: OutputColumn[]): string[] {
  const plain = columns.filter((column) => !column.aggregate);
  if (plain.length === 0 || plain.length === columns.length) return [];
  return [`GROUP BY ${plain.map(reference).join(', ')}`];
}

function orderClause(columns: OutputColumn[]): string[] {
  const sorted = columns
    .filter((column) => column.sort)
    .map((column) => `${expression(column)}${column.sort === 'desc' ? ' DESC' : ''}`);
  return sorted.length === 0 ? [] : [`ORDER BY ${sorted.join(', ')}`];
}

/** Empty until a table is chosen. `buildSelect(emptyDesign('public'))` is `''`. */
export function buildSelect(design: QueryDesign): string {
  if (design.tables.length === 0) return '';
  const { columns, distinct, limit } = design;
  const items = columns.length
    ? columns.map((column) => selectItem(column, columns)).join(',\n       ')
    : '*';
  const lines = [
    `SELECT ${distinct ? 'DISTINCT ' : ''}${items}`,
    ...design.tables.map((table, index) => fromLine(design, table, index)),
    ...whereClause(design),
    ...groupClause(columns),
    ...orderClause(columns),
    ...(limit !== null && limit > 0 ? [`LIMIT ${Math.floor(limit)}`] : []),
  ];
  return `${lines.join('\n')};\n`;
}
