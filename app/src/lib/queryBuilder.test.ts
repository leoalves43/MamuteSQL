import { describe, expect, it } from 'vitest';
import { QueryBuilder } from './queryBuilder.svelte';
import type { ErDiagram } from './types';

const column = (name: string) => ({
  name,
  type_name: 'int',
  primary_key: false,
  foreign_key: false,
});
const shop: ErDiagram = {
  schema: 'shop',
  tables: ['client', 'order', 'item'].map((name) => ({
    name,
    columns: [column('id'), column(`${name}_ref`)],
  })),
  links: [
    {
      name: 'fk',
      from_table: 'order',
      from_columns: ['order_ref'],
      to_schema: 'shop',
      to_table: 'client',
      to_columns: ['id'],
    },
  ],
};

class FixedCatalog {
  async load(): Promise<ErDiagram> {
    return shop;
  }
}

async function ready(): Promise<QueryBuilder> {
  const builder = new QueryBuilder(new FixedCatalog());
  await builder.load();
  return builder;
}

describe('QueryBuilder', () => {
  it('joins a linked table by itself, in either direction', async () => {
    const builder = await ready();
    builder.addTable('client');
    builder.addTable('order');
    expect(builder.sql).toContain('JOIN "shop"."order" ON "client"."id" = "order"."order_ref"');
    expect(builder.available.map((table) => table.name)).toEqual(['item']);
  });

  it('crosses an unlinked table until columns are chosen', async () => {
    const builder = await ready();
    builder.addTable('client');
    builder.addTable('item');
    expect(builder.sql).toContain('CROSS JOIN "shop"."item"');
    builder.addPair(1);
    expect(builder.sql).toContain('JOIN "shop"."item" ON "client"."id" = "item"."id"');
  });

  it('removing a table takes its columns, conditions and joins with it', async () => {
    const builder = await ready();
    builder.addTable('client');
    builder.addTable('order');
    builder.toggleColumn('client', 'id');
    builder.addCondition();
    builder.removeTable('client');
    expect(builder.sql).toBe('SELECT *\nFROM "shop"."order"\nLIMIT 100;\n');
  });

  it('keeps the failure to show', async () => {
    const builder = new QueryBuilder({ load: () => Promise.reject('boom') });
    await builder.load();
    expect(builder.error).toBe('boom');
  });
});
