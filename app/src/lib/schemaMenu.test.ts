import { describe, expect, it } from 'vitest';
import { schemaMenu, toolMenu } from './schemaMenu';

describe('schemaMenu', () => {
  it('offers the query builder first and runs the chosen action', () => {
    let built = 0;
    const nothing = () => {};
    const actions = { backup: nothing, compare: nothing, copyTables: nothing, diagram: nothing };
    const entries = schemaMenu({ ...actions, build: () => built++ });
    const first = entries[0]!;
    if (first.kind !== 'item') throw new Error(`expected an item, got ${first.kind}`);
    expect(first.id).toBe('query-builder');
    first.onselect();
    expect(built).toBe(1);
    expect(entries).toHaveLength(5);
  });
});

describe('toolMenu', () => {
  it('lists the server configuration among the tools', () => {
    const nothing = () => {};
    const actions = { instance: nothing, roles: nothing, compare: nothing, monitor: nothing };
    const ids = toolMenu({ ...actions, configure: nothing }).map((e) => 'id' in e && e.id);
    expect(ids).toContain('config');
  });
});
