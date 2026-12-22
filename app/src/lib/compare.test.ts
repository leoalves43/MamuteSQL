import { describe, expect, it } from 'vitest';
import { CompareForm, type CompareBackend } from './compare.svelte';
import type { Difference, SchemaRef } from './types';

const difference = (name: string, patch: Partial<Difference> = {}): Difference => ({
  id: `table::${name}`,
  kind: 'table',
  table: null,
  name,
  change: 'only_in_source',
  source: 'x',
  target: null,
  statements: [],
  notes: [],
  destructive: false,
  ...patch,
});

class FakeCompare implements CompareBackend {
  found: Difference[] = [];
  failure: string | null = null;
  scripted: Difference[][] = [];
  schemaNames = async (database: string) => [`${database}_a`, `${database}_b`];
  compare = async (_source: SchemaRef, _target: SchemaRef) => {
    if (this.failure) throw this.failure;
    return this.found;
  };
  script = async (_target: SchemaRef, chosen: Difference[]) => {
    this.scripted.push(chosen);
    return 'BEGIN;';
  };
}

const form = (backend: FakeCompare) =>
  new CompareForm(backend, ['shop'], { database: 'shop', schema: 'a' });

describe('compare form', () => {
  it('needs two different schemas before it compares', () => {
    const compare = form(new FakeCompare());
    expect(compare.canCompare).toBe(false);
    compare.target.schema = 'a';
    expect(compare.canCompare).toBe(false);
    compare.target.schema = 'b';
    expect(compare.canCompare).toBe(true);
  });

  it('ticks everything but removals', async () => {
    const backend = new FakeCompare();
    backend.found = [
      difference('new'),
      difference('old', { change: 'only_in_target', destructive: true }),
    ];
    const compare = form(backend);
    compare.target.schema = 'b';
    await compare.compare();
    expect(compare.chosen.map((d) => d.name)).toEqual(['new']);
    compare.toggle('table::old');
    expect(compare.chosen.map((d) => d.name)).toEqual(['new', 'old']);
    compare.toggle('table::new');
    expect(compare.chosen.map((d) => d.name)).toEqual(['old']);
  });

  it('groups by kind in dependency order and hides empty groups', async () => {
    const backend = new FakeCompare();
    backend.found = [
      difference('v', { id: 'view::v', kind: 'view' }),
      difference('t'),
      difference('s', { id: 'sequence::s', kind: 'sequence' }),
    ];
    const compare = form(backend);
    compare.target.schema = 'b';
    await compare.compare();
    expect(compare.groups.map((group) => group.kind)).toEqual(['sequence', 'table', 'view']);
  });

  it('shows the failure and keeps no stale list', async () => {
    const backend = new FakeCompare();
    const compare = form(backend);
    compare.target.schema = 'b';
    await compare.compare();
    backend.failure = 'permission denied for schema b';
    await compare.compare();
    expect(compare.error).toContain('permission denied for schema b');
    expect(compare.differences).toBeNull();
  });

  it('builds the script only from what is ticked', async () => {
    const backend = new FakeCompare();
    backend.found = [difference('new')];
    const compare = form(backend);
    compare.target.schema = 'b';
    await compare.compare();
    compare.toggle('table::new');
    expect(await compare.script()).toBeNull();
    compare.toggle('table::new');
    expect(await compare.script()).toBe('BEGIN;');
    expect(backend.scripted[0]?.map((d) => d.name)).toEqual(['new']);
  });

  it('asks for a database schemas once', async () => {
    const compare = form(new FakeCompare());
    await compare.loadSchemas('shop');
    await compare.loadSchemas('shop');
    expect(compare.schemas['shop']).toEqual(['shop_a', 'shop_b']);
  });
});
