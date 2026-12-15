import { describe, expect, it } from 'vitest';
import {
  MAX_RECENT,
  loadRecent,
  recentFor,
  saveRecent,
  touchRecent,
  type RecentObject,
} from './recentObjects';

const item = (name: string, database = 'geo'): RecentObject => ({
  serverId: 's1',
  database,
  schema: 'public',
  name,
  kind: 'table',
});

class FakeStorage {
  items = new Map<string, string>();
  getItem(key: string): string | null {
    return this.items.get(key) ?? null;
  }
  setItem(key: string, value: string): void {
    this.items.set(key, value);
  }
}

describe('touchRecent', () => {
  it('puts the latest first and moves a repeat to the front without duplicating', () => {
    const list = touchRecent(touchRecent(touchRecent([], item('a')), item('b')), item('a'));
    expect(list.map((i) => i.name)).toEqual(['a', 'b']);
  });
  it('caps the list', () => {
    let list: RecentObject[] = [];
    for (let i = 0; i < MAX_RECENT + 5; i++) list = touchRecent(list, item(`t${i}`));
    expect(list).toHaveLength(MAX_RECENT);
    expect(list[0]?.name).toBe(`t${MAX_RECENT + 4}`);
  });
});

describe('recentFor', () => {
  it('keeps only the given server and database', () => {
    const list = [item('a'), item('b', 'other')];
    expect(recentFor(list, 's1', 'geo').map((i) => i.name)).toEqual(['a']);
  });
});

describe('persistence', () => {
  it('round-trips and survives corrupt or foreign data', () => {
    const store = new FakeStorage();
    saveRecent(store, [item('a')]);
    expect(loadRecent(store)).toEqual([item('a')]);
    store.setItem('mamutesql.recentObjects', '{"not":"a list"}');
    expect(loadRecent(store)).toEqual([]);
    store.setItem('mamutesql.recentObjects', '{bad');
    expect(loadRecent(store)).toEqual([]);
  });
});
