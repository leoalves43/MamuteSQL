import { describe, expect, it } from 'vitest';
import { schemaMenu } from './schemaMenu';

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
