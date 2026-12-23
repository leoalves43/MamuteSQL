// Specs 020 and 022: the SELECT a design describes. Pure: no window, no server.
import {
  needsSubquery,
  resultNames,
  type ColumnRef,
  type Condition,
  type OutputColumn,
  type QueryDesign,
  type QuerySource,
  type TotalCondition,
} from './queryDesign';

export const quoteName = (name: string) => `"${name.replaceAll('"', '""')}"`;

const reference = ({ table, column }: ColumnRef) => `${quoteName(table)}.${quoteName(column)}`;

/** A `:name` stays a parameter; anything else is a string the server coerces to the column type. */
export function conditionValue(value: string): string {
  if (/^:[A-Za-z_]\w*$/.test(value)) return value;
  const doubled = value.replaceAll("'", "''");
  return value.includes('\\') ? `E'${doubled.replaceAll('\\', '\\\\')}'` : `'${doubled}'`;
}

function applied(column: OutputColumn): string {
  const name = reference(column);
  switch (column.func) {
    case undefined:
    case '':
      return name;
    case 'year':
    case 'month':
    case 'day':
      return `extract(${column.func} FROM ${name})`;
    case 'date':
      return `${name}::date`;
    case 'coalesce':
      return `coalesce(${name}, ${conditionValue(column.fallback ?? '')})`;
    default:
      return `${column.func}(${name})`;
  }
}

const expression = (column: OutputColumn) =>
  column.aggregate ? `${column.aggregate}(${applied(column)})` : applied(column);

function selectList(columns: OutputColumn[]): string {
  if (columns.length === 0) return '*';
  const names = resultNames(columns);
  const items = columns.map((column, at) => {
    // A plain column already carries its name.
    const written = expression(column);
    return written === reference(column) && names[at] === column.column
      ? written
      : `${written} AS ${quoteName(names[at]!)}`;
  });
  return items.join(',\n       ');
}

const indented = (sql: string) => sql.replace(/^/gm, '    ');

const parenthesised = (design: QueryDesign) => `(\n${indented(queryText(design))}\n)`;

/** `"shop"."order"`, `… AS "other"` or `(SELECT …) AS "name"`; null while a subquery is empty. */
function sourceText(source: QuerySource): string | null {
  if (source.sub) {
    if (source.sub.tables.length === 0) return null;
    return `${parenthesised(source.sub)} AS ${quoteName(source.alias)}`;
  }
  const name = `${quoteName(source.schema)}.${quoteName(source.name)}`;
  return source.alias === source.name ? name : `${name} AS ${quoteName(source.alias)}`;
}

const JOIN_WORDS = { inner: 'JOIN', left: 'LEFT JOIN', right: 'RIGHT JOIN', full: 'FULL JOIN' };

function fromLines(design: QueryDesign): string[] {
  const written: string[] = [];
  for (const source of design.tables) {
    const text = sourceText(source);
    if (text === null) continue;
    if (written.length === 0) written.push(`FROM ${text}`);
    else if (source.on.length === 0) written.push(`CROSS JOIN ${text}`);
    else {
      const pairs = source.on.map(
        (pair) =>
          `${reference(pair.other)} = ${reference({ table: source.alias, column: pair.column })}`,
      );
      written.push(`${JOIN_WORDS[source.kind]} ${text} ON ${pairs.join(' AND ')}`);
    }
  }
  return written;
}

/** Null for a condition still missing its value or subquery: left out, not compared with ''. */
function conditionText(condition: Condition): string | null {
  const { operator, sub, outer, value } = condition;
  const left = `${reference(condition)} ${operator}`;
  if (operator.startsWith('IS')) return left;
  if (needsSubquery(operator) || sub) {
    if (!sub || sub.tables.length === 0) return null;
    const right = parenthesised(sub);
    return operator.endsWith('EXISTS') ? `${operator} ${right}` : `${left} ${right}`;
  }
  if (outer) return `${left} ${reference(outer)}`;
  return value === '' ? null : `${left} ${conditionValue(value)}`;
}

function whereClause(design: QueryDesign): string[] {
  const written = design.conditions.map(conditionText).filter((text) => text !== null);
  if (written.length === 0) return [];
  return [`WHERE ${written.join(design.matchAny ? '\n   OR ' : '\n  AND ')}`];
}

const totalText = (total: TotalCondition) =>
  `${total.aggregate}(${reference(total)}) ${total.operator} ${conditionValue(total.value)}`;

/** HAVING needs chosen columns: with `*` there is nothing valid to group by. */
function totalsOf(design: QueryDesign): TotalCondition[] {
  return design.columns.length ? design.having.filter((total) => total.value !== '') : [];
}

function groupClause(design: QueryDesign): string[] {
  const plain = design.columns.filter((column) => !column.aggregate);
  const totals = totalsOf(design);
  const grouped = plain.length < design.columns.length || totals.length > 0;
  const group = grouped && plain.length ? [`GROUP BY ${plain.map(applied).join(', ')}`] : [];
  if (totals.length === 0) return group;
  return [...group, `HAVING ${totals.map(totalText).join(design.matchAny ? ' OR ' : ' AND ')}`];
}

/** A union is ordered by position: its columns have no table to name. */
function orderClause(design: QueryDesign): string[] {
  const sorted = design.columns.flatMap((column, at) => {
    if (!column.sort) return [];
    const by = design.unions.length ? String(at + 1) : expression(column);
    return [`${by}${column.sort === 'desc' ? ' DESC' : ''}`];
  });
  return sorted.length === 0 ? [] : [`ORDER BY ${sorted.join(', ')}`];
}

function selectLines(design: QueryDesign): string[] {
  return [
    `SELECT ${design.distinct ? 'DISTINCT ' : ''}${selectList(design.columns)}`,
    ...fromLines(design),
    ...whereClause(design),
    ...groupClause(design),
  ];
}

/** One query with its unions; its order and limit apply to the whole. No trailing semicolon. */
export function queryText(design: QueryDesign): string {
  const parts = design.unions
    .filter((part) => part.design.tables.length > 0)
    .flatMap((part) => [part.all ? 'UNION ALL' : 'UNION', ...selectLines(part.design)]);
  const { limit } = design;
  return [
    ...selectLines(design),
    ...parts,
    ...orderClause(design),
    ...(limit !== null && limit > 0 ? [`LIMIT ${Math.floor(limit)}`] : []),
  ].join('\n');
}

/** Empty until a table is chosen. `buildSelect(emptyDesign('public'))` is `''`. */
export function buildSelect(design: QueryDesign): string {
  return design.tables.length === 0 ? '' : `${queryText(design)};\n`;
}
