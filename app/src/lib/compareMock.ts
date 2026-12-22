// Demo data for the compare dialog (spec 015), so it can be opened in a plain browser.
import type { Difference, ErDiagram } from './types';

const only = (
  kind: Difference['kind'],
  name: string,
  sql: string,
  table: string | null = null,
) => ({
  id: `${kind}:${table ?? ''}:${name}`,
  kind,
  table,
  name,
  statements: [{ phase: 'create_table', sql }],
  notes: [],
});

export const DEMO_DIFFERENCES: Difference[] = [
  {
    ...only('table', 'invoices', 'CREATE TABLE "stage"."invoices" (id integer)'),
    change: 'only_in_source',
    source: 'id integer NOT NULL\ntotal numeric(12,2)',
    target: null,
    destructive: false,
  },
  {
    ...only('column', 'email', 'ALTER TABLE "orders" ADD COLUMN "email" text', 'orders'),
    change: 'only_in_source',
    source: '"email" text',
    target: null,
    destructive: false,
  },
  {
    ...only(
      'column',
      'total',
      'ALTER TABLE "orders" ALTER COLUMN "total" TYPE numeric(14,2)',
      'orders',
    ),
    change: 'different',
    source: '"total" numeric(14,2) NOT NULL',
    target: '"total" numeric(12,2) NOT NULL',
    destructive: false,
  },
  {
    ...only('table', 'old_logs', 'DROP TABLE "old_logs"'),
    change: 'only_in_target',
    source: null,
    target: 'id integer\nmessage text',
    destructive: true,
  },
];

export const demoScript = (chosen: Difference[]): string =>
  `BEGIN;\n${chosen.flatMap((d) => d.statements.map((s) => `${s.sql};\n`)).join('')}COMMIT;\n`;

const column = (name: string, type_name: string, primary_key = false, foreign_key = false) => ({
  name,
  type_name,
  primary_key,
  foreign_key,
});

/** A small shop schema with a composite key and a table of another schema. */
export const DEMO_ER: ErDiagram = {
  schema: 'public',
  tables: [
    { name: 'customers', columns: [column('id', 'integer', true), column('name', 'text')] },
    {
      name: 'orders',
      columns: [
        column('id', 'integer', true),
        column('customer_id', 'integer', false, true),
        column('country', 'text', false, true),
        column('total', 'numeric(12,2)'),
      ],
    },
    {
      name: 'order_items',
      columns: [
        column('order_id', 'integer', true, true),
        column('product_id', 'integer', true, true),
        column('quantity', 'integer'),
      ],
    },
    { name: 'products', columns: [column('id', 'integer', true), column('title', 'text')] },
    { name: 'audit_log', columns: [column('id', 'bigint', true), column('message', 'text')] },
  ],
  links: [
    ['orders_customer_fk', 'orders', ['customer_id'], 'public', 'customers'],
    ['orders_country_fk', 'orders', ['country'], 'geo', 'countries'],
    ['items_order_fk', 'order_items', ['order_id'], 'public', 'orders'],
    ['items_product_fk', 'order_items', ['product_id'], 'public', 'products'],
  ].map(([name, from, columns, schema, to]) => ({
    name: name as string,
    from_table: from as string,
    from_columns: columns as string[],
    to_schema: schema as string,
    to_table: to as string,
    to_columns: ['id'],
  })),
};
