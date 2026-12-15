import { describe, expect, it } from 'vitest';
import {
  EMPTY_BOOK,
  MAX_LOG_ENTRIES,
  addFavorite,
  appendLog,
  defaultFavoriteName,
  loadBook,
  removeFavorite,
  saveBook,
  type LogEntry,
} from './queryLog';

const entry = (sql: string, at = 1): LogEntry => ({ sql, at, elapsedMs: 5, ok: true });

class FakeStorage {
  items = new Map<string, string>();
  getItem(key: string): string | null {
    return this.items.get(key) ?? null;
  }
  setItem(key: string, value: string): void {
    this.items.set(key, value);
  }
}

describe('appendLog', () => {
  it('puts the newest first', () => {
    const book = appendLog(appendLog(EMPTY_BOOK, entry('a')), entry('b'));
    expect(book.log.map((e) => e.sql)).toEqual(['b', 'a']);
  });
  it('replaces an immediate repeat instead of stacking it', () => {
    const book = appendLog(appendLog(EMPTY_BOOK, entry('a', 1)), entry('a', 2));
    expect(book.log).toEqual([entry('a', 2)]);
  });
  it('caps the history', () => {
    let book = EMPTY_BOOK;
    for (let i = 0; i < MAX_LOG_ENTRIES + 10; i++) book = appendLog(book, entry(`q${i}`));
    expect(book.log).toHaveLength(MAX_LOG_ENTRIES);
    expect(book.log[0]?.sql).toBe(`q${MAX_LOG_ENTRIES + 9}`);
  });
});

describe('favorites', () => {
  it('adds once per statement text and removes by id', () => {
    const fav = { id: '1', name: 'n', sql: 'select 1' };
    const added = addFavorite(addFavorite(EMPTY_BOOK, fav), { ...fav, id: '2' });
    expect(added.favorites).toEqual([fav]);
    expect(removeFavorite(added, '1').favorites).toEqual([]);
  });
  it('names a favorite after its first line, shortened', () => {
    expect(defaultFavoriteName('\nselect 1\nfrom t')).toBe('select 1');
    expect(defaultFavoriteName('x'.repeat(60))).toHaveLength(40);
  });
});

describe('persistence', () => {
  it('round-trips and survives corrupt storage', () => {
    const store = new FakeStorage();
    const book = appendLog(EMPTY_BOOK, entry('a'));
    saveBook(store, book);
    expect(loadBook(store)).toEqual(book);
    store.setItem('mamutesql.queryBook', '{bad');
    expect(loadBook(store)).toEqual(EMPTY_BOOK);
  });
});
