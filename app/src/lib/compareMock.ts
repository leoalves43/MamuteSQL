// Demo data for the compare dialog (spec 015), so it can be opened in a plain browser.
import type { Difference } from './types';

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
