import { describe, expect, it } from 'vitest';
import { buildSelect, conditionValue, emptyDesign, type QueryDesign } from './queryBuild';

const joined: QueryDesign = {
  ...emptyDesign('shop'),
  tables: [
    { name: 'order', kind: 'inner', on: [] },
    {
      name: 'client',
      kind: 'left',
      on: [{ other: { table: 'order', column: 'client_id' }, column: 'id' }],
    },
  ],
};

describe('buildSelect', () => {
  it('is empty with no table', () => {
    expect(buildSelect(emptyDesign('shop'))).toBe('');
  });

  it('selects everything from one table, limited', () => {
    const one = { ...emptyDesign('shop'), tables: [{ name: 'a"b', kind: 'inner', on: [] }] };
    expect(buildSelect(one as QueryDesign)).toBe('SELECT *\nFROM "shop"."a""b"\nLIMIT 100;\n');
  });

  it('writes joins, totals, grouping, conditions and order', () => {
    const sql = buildSelect({
      ...joined,
      limit: null,
      columns: [
        { table: 'client', column: 'name', aggregate: '', sort: '' },
        { table: 'order', column: 'id', aggregate: 'count', sort: 'desc' },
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
      tables: [joined.tables[0]!, { name: 'client', kind: 'inner', on: [] }],
      columns: [
        { table: 'order', column: 'id', aggregate: '', sort: 'asc' },
        { table: 'client', column: 'id', aggregate: '', sort: '' },
      ],
    });
    expect(sql).toContain('SELECT DISTINCT "order"."id" AS "order_id"');
    expect(sql).toContain('CROSS JOIN "shop"."client"');
    expect(sql).toContain('ORDER BY "order"."id"\n');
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
