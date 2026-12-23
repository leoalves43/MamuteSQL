import { describe, expect, it } from 'vitest';
import { QueryBuilder, type QueryCatalog } from './queryBuilder.svelte';
import type { ErDiagram, ErLink } from './types';

const column = (name: string) => ({
  name,
  type_name: 'int',
  primary_key: false,
  foreign_key: false,
});
const link = (from: string, columns: string, schema: string, to: string): ErLink => ({
  name: `${from}_fk`,
  from_table: from,
  from_columns: [columns],
  to_schema: schema,
  to_table: to,
  to_columns: ['id'],
});
const catalog = (schema: string, names: string[], links: ErLink[]): ErDiagram => ({
  schema,
  tables: names.map((name) => ({ name, columns: [column('id'), column(`${name}_ref`)] })),
  links,
});

class FixedCatalog implements QueryCatalog {
  async schemas() {
    return ['shop', 'geo'];
  }
  async load(schema: string): Promise<ErDiagram> {
    if (schema === 'geo') return catalog('geo', ['country'], []);
    return catalog(
      'shop',
      ['client', 'order', 'item', 'employee'],
      [
        link('order', 'order_ref', 'shop', 'client'),
        link('client', 'client_ref', 'geo', 'country'),
        link('employee', 'employee_ref', 'shop', 'employee'),
      ],
    );
  }
}

async function ready(): Promise<QueryBuilder> {
  const builder = new QueryBuilder(new FixedCatalog(), 'shop');
  await builder.load();
  return builder;
}

describe('QueryBuilder', () => {
  it('joins a linked table by itself, in either direction', async () => {
    const builder = await ready();
    builder.addTable('client');
    builder.addTable('order');
    expect(builder.sql).toContain('JOIN "shop"."order" ON "client"."id" = "order"."order_ref"');
  });

  it('joins across schemas', async () => {
    const builder = await ready();
    builder.addTable('client');
    await builder.browse('geo');
    builder.addTable('country');
    expect(builder.sql).toContain('JOIN "geo"."country" ON "client"."client_ref" = "country"."id"');
  });

  it('adds the same table twice, renaming carries the references', async () => {
    const builder = await ready();
    builder.addTable('employee');
    builder.addTable('employee');
    builder.toggleColumn('employee_2', 'id');
    builder.rename(builder.design.tables[1]!, 'boss');
    expect(builder.sql).toContain('SELECT "boss"."id"');
    expect(builder.sql).toContain(
      'JOIN "shop"."employee" AS "boss" ON "employee"."employee_ref" = "boss"."id"',
    );
  });

  it('crosses an unlinked table until columns are chosen', async () => {
    const builder = await ready();
    builder.addTable('client');
    builder.addTable('item');
    expect(builder.sql).toContain('CROSS JOIN "shop"."item"');
    builder.addPair(1);
    expect(builder.sql).toContain('JOIN "shop"."item" ON "client"."id" = "item"."id"');
  });

  it('removing a table takes its columns, conditions, totals and joins with it', async () => {
    const builder = await ready();
    builder.addTable('client');
    builder.addTable('order');
    builder.toggleColumn('client', 'id');
    builder.addCondition();
    builder.addTotal();
    builder.removeTable('client');
    expect(builder.sql).toBe('SELECT *\nFROM "shop"."order"\nLIMIT 100;\n');
  });

  it('edits a subquery source and offers what it selects', async () => {
    const builder = await ready();
    builder.addSubquery();
    builder.addTable('order');
    builder.toggleColumn('order', 'id');
    builder.back(0);
    expect(builder.columnsOf('sub').map((entry) => entry.name)).toEqual(['id']);
    expect(builder.sql).toContain('FROM (\n    SELECT "order"."id"');
  });

  it('a condition subquery can compare with the outer query, following a rename', async () => {
    const builder = await ready();
    builder.addTable('client');
    builder.addCondition();
    builder.setOperator(builder.design.conditions[0]!, 'EXISTS');
    builder.open('condition', 'exists', builder.design.conditions[0]!.sub!);
    builder.addTable('order');
    builder.addCondition();
    builder.compareWith(builder.design.conditions[0]!, 'outer');
    builder.back(0);
    builder.rename(builder.design.tables[0]!, 'buyer');
    expect(builder.sql).toContain('WHERE "order"."id" = "buyer"."id"');
    builder.setOperator(builder.design.conditions[0]!, '=');
    expect(builder.sql).not.toContain('EXISTS');
  });

  it('unites a second query and notes a different number of columns', async () => {
    const builder = await ready();
    builder.addTable('client');
    builder.toggleColumn('client', 'id');
    builder.addUnion();
    builder.addTable('order');
    expect(builder.mismatched(builder.design)).toBe(true);
    builder.toggleColumn('order', 'id');
    expect(builder.mismatched(builder.design)).toBe(false);
    expect(builder.sql).toContain('UNION\nSELECT "order"."id"');
  });

  it('keeps the failure to show', async () => {
    const builder = new QueryBuilder(
      { schemas: async () => [], load: () => Promise.reject('boom') },
      'shop',
    );
    await builder.load();
    expect(builder.error).toBe('boom');
  });
});
