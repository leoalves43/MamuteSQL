import { describe, expect, it } from 'vitest';
import {
  findTabFor,
  activateTab,
  addTab,
  closeTab,
  deserializeTabs,
  emptyTabs,
  moveTab,
  nextTitle,
  queryTabIds,
  renameTab,
  serializeTabs,
  setSql,
  type QueryTab,
  type TabsState,
  findTableTab,
} from './tabs';

const tab = (id: string): QueryTab => ({ id, title: id, sql: '', serverId: 's', database: 'd' });
const strip = (...ids: string[]): TabsState =>
  ids.reduce((state, id) => addTab(state, tab(id)), emptyTabs);
const ids = (state: TabsState) => state.tabs.map((t) => t.id);

describe('tabs like a browser', () => {
  it('adds at the end and activates the new tab', () => {
    const state = strip('a', 'b', 'c', 'd', 'e');
    expect(ids(state)).toEqual(['a', 'b', 'c', 'd', 'e']);
    expect(state.activeId).toBe('e');
  });

  it('closing the active tab activates the right neighbour, else the left, else nothing', () => {
    const state = activateTab(strip('a', 'b', 'c'), 'b');
    expect(closeTab(state, 'b').activeId).toBe('c');
    expect(closeTab(strip('a', 'b'), 'b').activeId).toBe('a');
    expect(closeTab(strip('a'), 'a')).toEqual(emptyTabs);
  });

  it('closing an inactive tab keeps the active one', () => {
    const state = closeTab(strip('a', 'b', 'c'), 'a');
    expect(ids(state)).toEqual(['b', 'c']);
    expect(state.activeId).toBe('c');
  });

  it('reorders by moving a tab to an index, clamped to the ends', () => {
    expect(ids(moveTab(strip('a', 'b', 'c'), 'c', 0))).toEqual(['c', 'a', 'b']);
    expect(ids(moveTab(strip('a', 'b', 'c'), 'a', 99))).toEqual(['b', 'c', 'a']);
    expect(ids(moveTab(strip('a', 'b'), 'zzz', 0))).toEqual(['a', 'b']);
  });

  it('numbers titles per database', () => {
    const state = addTab(emptyTabs, { ...tab('1'), title: 'Geo' });
    expect(nextTitle(emptyTabs, 'Geo')).toBe('Geo');
    expect(nextTitle(state, 'Geo')).toBe('Geo 2');
  });
});

describe('persistence', () => {
  it('survives a restart with sql and active tab intact', () => {
    const state = setSql(strip('a', 'b'), 'a', 'select 1');
    const restored = deserializeTabs(serializeTabs(state));
    expect(restored).toEqual(state);
  });

  it('falls back to an empty strip on garbage and drops malformed tabs', () => {
    expect(deserializeTabs(null)).toEqual(emptyTabs);
    expect(deserializeTabs('{nope')).toEqual(emptyTabs);
    const mixed = JSON.stringify({ tabs: [tab('ok'), { id: 5 }], activeId: 'gone' });
    expect(deserializeTabs(mixed)).toEqual({ tabs: [tab('ok')], activeId: 'ok' });
  });
});

describe('findTabFor', () => {
  const tab = (id: string, serverId: string, database: string) => ({
    id,
    title: id,
    sql: '',
    serverId,
    database,
  });
  it('finds the first tab of that server and database, and nothing for others', () => {
    const state = {
      tabs: [tab('a', 's1', 'geo'), tab('b', 's1', 'geo'), tab('c', 's2', 'geo')],
      activeId: 'a',
    };
    expect(findTabFor(state, 's1', 'geo')?.id).toBe('a');
    expect(findTabFor(state, 's2', 'geo')?.id).toBe('c');
    expect(findTabFor(state, 's1', 'other')).toBeUndefined();
  });
});

describe('table windows', () => {
  const query = { id: 'q', title: 'geo', sql: '', serverId: 's', database: 'd' };
  const table = { ...query, id: 't', table: { schema: 'geo', name: 'lotes' } };
  const state = addTab(addTab(emptyTabs, table), query);

  it('are found by their table, never taken for the query tab, and not restored', () => {
    expect(findTableTab(state, 's', 'd', 'geo', 'lotes')?.id).toBe('t');
    expect(findTableTab(state, 's', 'd', 'geo', 'other')).toBeUndefined();
    expect(findTabFor(state, 's', 'd')?.id).toBe('q');
    expect(deserializeTabs(serializeTabs(state)).tabs).toEqual([query]);
  });
});

describe('several queries per database', () => {
  it('keeps the active query on a tree click, else takes the first of that database', () => {
    const state = strip('a', 'b');
    expect(findTabFor(state, 's', 'd')?.id).toBe('b');
    const elsewhere = addTab(state, { ...tab('o'), database: 'other' });
    expect(findTabFor(elsewhere, 's', 'd')?.id).toBe('a');
  });
  it('names a new tab with the first free number', () => {
    const state = strip('Geo', 'Geo 3');
    expect(nextTitle(state, 'Geo')).toBe('Geo 2');
    expect(nextTitle(closeTab(state, 'Geo'), 'Geo')).toBe('Geo');
  });
  it('renames, keeping the old name when the new one is blank', () => {
    const state = strip('a');
    expect(renameTab(state, 'a', '  Lotes ').tabs[0]?.title).toBe('Lotes');
    expect(renameTab(state, 'a', '   ')).toBe(state);
  });
  it('lists the query tabs of one database, without table windows or other databases', () => {
    let state = strip('a', 'b');
    state = addTab(state, { ...tab('t'), table: { schema: 'public', name: 'x' } });
    state = addTab(state, { ...tab('o'), database: 'other' });
    expect(queryTabIds(state, tab('a'))).toEqual(['a', 'b']);
  });
});
