import { describe, expect, it } from 'vitest';
import { buildSelect, conditionValue } from './queryBuild';
import {
  emptyDesign,
  freeAlias,
  queriesIn,
  type OutputColumn,
  type QueryDesign,
  type QuerySource,
} from './queryDesign';

const table = (name: string, alias = name): QuerySource => ({
  schema: 'shop',
  name,
  alias,
  kind: 'inner',
  on: [],
});
const column = (table: string, name: string, extra: Partial<OutputColumn> = {}): OutputColumn => ({
  table,
  column: name,
  aggregate: '',
  sort: '',
  ...extra,
});
const query = (extra: Partial<QueryDesign>): QueryDesign => ({
  ...emptyDesign('shop', null),
  tables: [table('order')],
  ...extra,
});
const joined = query({
  tables: [
    table('order'),
    {
      ...table('client'),
      kind: 'left',
      on: [{ other: { table: 'order', column: 'client_id' }, column: 'id' }],
    },
  ],
});

describe('buildSelect', () => {
  it('is empty with no table', () => {
    expect(buildSelect(emptyDesign('shop'))).toBe('');
  });

  it('selects everything from one table, limited', () => {
    const one = { ...emptyDesign('shop'), tables: [table('a"b')] };
    expect(buildSelect(one)).toBe('SELECT *\nFROM "shop"."a""b"\nLIMIT 100;\n');
  });

  it('writes joins, totals, grouping, conditions and order', () => {
    const sql = buildSelect({
      ...joined,
      columns: [
        column('client', 'name'),
        column('order', 'id', { aggregate: 'count', sort: 'desc' }),
      ],
      conditions: [
        { table: 'order', column: 'id', operator: '>', value: '5' },
        { table: 'client', column: 'name', operator: 'IS NOT NULL', value: '' },
        { table: 'client', column: 'name', operator: '=', value: '' },
      ],
    });
    expect(sql).toBe(
      'SELECT "client"."name",\n       count("order"."id") AS "count_id"\n' +
        'FROM "shop"."order"\n' +
        'LEFT JOIN "shop"."client" ON "order"."client_id" = "client"."id"\n' +
        'WHERE "order"."id" > \'5\'\n  AND "client"."name" IS NOT NULL\n' +
        'GROUP BY "client"."name"\n' +
        'ORDER BY count("order"."id") DESC;\n',
    );
  });

  it('names repeated columns and crosses a table with no join columns', () => {
    const sql = buildSelect({
      ...joined,
      distinct: true,
      tables: [table('order'), table('client')],
      columns: [column('order', 'id', { sort: 'asc' }), column('client', 'id')],
    });
    expect(sql).toContain('SELECT DISTINCT "order"."id" AS "order_id"');
    expect(sql).toContain('CROSS JOIN "shop"."client"');
    expect(sql).toContain('ORDER BY "order"."id";');
  });

  it('aliases a second copy and writes right and full joins', () => {
    const on = [{ other: { table: 'order', column: 'id' }, column: 'parent' }];
    const sql = buildSelect(
      query({
        tables: [
          table('order'),
          { ...table('order', 'order_2'), kind: 'right', on },
          { ...table('order', 'order_3'), kind: 'full', on },
        ],
      }),
    );
    expect(sql).toContain('RIGHT JOIN "shop"."order" AS "order_2" ON');
    expect(sql).toContain('FULL JOIN "shop"."order" AS "order_3" ON');
  });

  it('applies the functions, grouping by the same expression', () => {
    const sql = buildSelect(
      query({
        columns: [
          column('order', 'at', { func: 'year' }),
          column('order', 'note', { func: 'coalesce', fallback: '-' }),
          column('order', 'day', { func: 'date' }),
          column('order', 'who', { func: 'upper', aggregate: 'count' }),
        ],
      }),
    );
    expect(sql).toContain('extract(year FROM "order"."at") AS "year_at"');
    expect(sql).toContain(`coalesce("order"."note", '-') AS "coalesce_note"`);
    expect(sql).toContain('count(upper("order"."who")) AS "count_who"');
    expect(sql).toContain(
      `GROUP BY extract(year FROM "order"."at"), coalesce("order"."note", '-'), "order"."day"::date`,
    );
  });

  it('writes HAVING, grouping the chosen columns', () => {
    const having = [
      { table: 'order', column: 'id', aggregate: 'count', operator: '>', value: '5' },
    ] as QueryDesign['having'];
    const sql = buildSelect(query({ columns: [column('order', 'client_id')], having }));
    expect(sql).toContain('GROUP BY "order"."client_id"\nHAVING count("order"."id") > \'5\'');
    expect(buildSelect(query({ having }))).not.toContain('HAVING');
  });

  it('unites queries and orders the whole by position', () => {
    const part = query({ tables: [table('old')], columns: [column('old', 'id')] });
    const sql = buildSelect(
      query({
        columns: [column('order', 'id', { sort: 'desc' })],
        limit: 5,
        unions: [{ all: true, design: part }],
      }),
    );
    expect(sql).toBe(
      'SELECT "order"."id"\nFROM "shop"."order"\nUNION ALL\nSELECT "old"."id"\nFROM "shop"."old"\n' +
        'ORDER BY 1 DESC\nLIMIT 5;\n',
    );
  });

  it('writes subqueries in FROM and in conditions, with a column of the outer query', () => {
    const inner = query({
      tables: [table('item')],
      conditions: [
        {
          table: 'item',
          column: 'order_id',
          operator: '=',
          value: '',
          outer: { table: 'big', column: 'id' },
        },
      ],
    });
    const sql = buildSelect(
      query({
        tables: [{ ...table(''), alias: 'big', sub: query({}) }],
        conditions: [
          { table: 'big', column: 'id', operator: 'EXISTS', value: '', sub: inner },
          { table: 'big', column: 'id', operator: 'IN', value: '', sub: query({}) },
          { table: 'big', column: 'id', operator: 'IN', value: '' },
        ],
      }),
    );
    expect(sql).toContain('FROM (\n    SELECT *\n    FROM "shop"."order"\n) AS "big"');
    expect(sql).toContain('WHERE EXISTS (\n    SELECT *\n    FROM "shop"."item"');
    expect(sql).toContain('WHERE "item"."order_id" = "big"."id"');
    expect(sql).toContain('AND "big"."id" IN (\n');
    expect(sql.match(/ IN \(/g)).toHaveLength(1);
  });
});

describe('design helpers', () => {
  it('finds a free alias and every nested query', () => {
    expect(freeAlias('a', ['a', 'a_2'])).toBe('a_3');
    const root = query({ unions: [{ all: false, design: query({}) }] });
    expect(queriesIn(root)).toHaveLength(2);
  });
});

describe('conditionValue', () => {
  it('keeps parameters and escapes text', () => {
    expect(conditionValue(':id')).toBe(':id');
    expect(conditionValue("O'Hara")).toBe("'O''Hara'");
    expect(conditionValue('a\\b')).toBe("E'a\\\\b'");
    expect(conditionValue(': no')).toBe("': no'");
  });
});
