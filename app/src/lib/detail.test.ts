import { describe, expect, it } from 'vitest';
import { childLabel, MasterDetail, type DetailBackend } from './detail.svelte';
import type { ResultSet, TableLink } from './types';

const link = (name: string, direction: 'incoming' | 'outgoing', other: string): TableLink => ({
  name,
  direction,
  child_schema: 's',
  child_table: direction === 'incoming' ? other : 'orders',
  child_columns: direction === 'incoming' ? ['order_id'] : ['customer'],
  parent_schema: 's',
  parent_table: direction === 'incoming' ? 'orders' : other,
  parent_columns: direction === 'incoming' ? ['id'] : ['id'],
});

const SET: ResultSet = { columns: ['n'], rows: [['1']], truncated: false } as ResultSet;

class FakeDetailBackend implements DetailBackend {
  counts: Record<string, number> = { lines: 3, audit: 0 };
  gate: Promise<void> = Promise.resolve();
  asked: string[] = [];
  failRows = false;
  constructor(readonly all: TableLink[]) {}
  abandoned = 0;
  abandon() {
    this.abandoned += 1;
  }
  async links() {
    return this.all;
  }
  async condition(columns: string[], values: (string | null)[], nullsMatch: boolean) {
    if (!nullsMatch && values.includes(null)) return null;
    return columns.map((column, at) => `${column}=${values[at]}`).join(' and ');
  }
  async count(_schema: string, table: string) {
    await this.gate;
    return this.counts[table] ?? 0;
  }
  async rows(_schema: string, table: string, condition: string) {
    this.asked.push(`${table}:${condition}`);
    if (this.failRows) throw 'server said no';
    return SET;
  }
}

const links = [
  link('lines_fk', 'incoming', 'lines'),
  link('audit_fk', 'incoming', 'audit'),
  link('cust_fk', 'outgoing', 'customers'),
];
const row = { columns: ['id', 'customer'], values: ['7', '3'] as (string | null)[] };

async function ready(backend = new FakeDetailBackend(links)) {
  const detail = new MasterDetail(backend);
  await detail.load();
  await detail.setShown(true);
  return { backend, detail };
}

describe('MasterDetail', () => {
  it('is available only when something points at the table', async () => {
    const { detail } = await ready(new FakeDetailBackend([links[2] as TableLink]));
    expect(detail.available).toBe(false);
    expect((await ready()).detail.available).toBe(true);
  });

  it('counts the matching rows of every child and shows the first tab', async () => {
    const { backend, detail } = await ready();
    await detail.select(row);
    expect(detail.states['lines_fk']).toEqual({
      kind: 'counted',
      condition: 'order_id=7',
      count: 3,
    });
    expect(detail.states['audit_fk']).toMatchObject({ count: 0 });
    expect(backend.asked).toEqual(['lines:order_id=7']);
    expect(detail.rows).toBe(SET);
  });

  it('a null key says so instead of querying', async () => {
    const { backend, detail } = await ready();
    await detail.select({ columns: ['id', 'customer'], values: [null, '3'] });
    expect(detail.states['lines_fk']).toEqual({ kind: 'null' });
    expect(backend.asked).toEqual([]);
  });

  it('lists the parents with their key value and a condition to open them', async () => {
    const { detail } = await ready();
    await detail.select(row);
    expect(detail.parentLines.map((line) => [line.shown, line.condition])).toEqual([['3', 'id=3']]);
    await detail.select({ columns: ['id', 'customer'], values: ['7', null] });
    expect(detail.parentLines[0]?.condition).toBeNull();
  });

  it('a newer selection wins over an older one that answers late', async () => {
    const { backend, detail } = await ready();
    let release = () => {};
    backend.gate = new Promise<void>((resolve) => (release = resolve));
    const older = detail.select({ columns: ['id', 'customer'], values: ['1', '1'] });
    backend.gate = Promise.resolve();
    await detail.select(row);
    release();
    await older;
    expect(detail.states['lines_fk']).toMatchObject({ condition: 'order_id=7' });
  });

  it('clearing the selection empties the panel; a failure stays in the panel', async () => {
    const { backend, detail } = await ready();
    await detail.select(row);
    await detail.select(null);
    expect(detail.hasSelection).toBe(false);
    expect(detail.states).toEqual({});
    backend.failRows = true;
    await detail.select(row);
    expect(detail.error).toBe('server said no');
  });

  it('names two keys from one child table by their columns', () => {
    const two = [link('a', 'incoming', 'audit'), link('b', 'incoming', 'audit')];
    expect(childLabel(two[0] as TableLink, two)).toBe('audit (order_id)');
    expect(childLabel(links[0] as TableLink, links)).toBe('lines');
  });

  it('a closed panel asks nothing, and asks for the row when opened', async () => {
    const { backend, detail } = await ready();
    await detail.setShown(false);
    await detail.select(row);
    expect(backend.asked).toEqual([]);
    await detail.setShown(true);
    expect(backend.asked).toEqual(['lines:order_id=7']);
  });

  it('abandons the running queries on a new row, tab and close', async () => {
    const { backend, detail } = await ready();
    const before = backend.abandoned;
    await detail.select(row);
    await detail.activate('audit_fk');
    await detail.setShown(false);
    expect(backend.abandoned - before).toBe(3);
  });

  it('a tab change while counting keeps the counts and shows the new tab', async () => {
    const { backend, detail } = await ready();
    let release = () => {};
    backend.gate = new Promise<void>((resolve) => (release = resolve));
    const counting = detail.select(row);
    await detail.activate('audit_fk');
    release();
    await counting;
    expect(detail.states['lines_fk']).toMatchObject({ count: 3 });
    expect(backend.asked).toEqual([]);
  });

  it('pins a whole row with nulls matching', async () => {
    const { detail } = await ready();
    expect(await detail.pinRow(['a'], ['1'])).toBe('a=1');
  });
});
