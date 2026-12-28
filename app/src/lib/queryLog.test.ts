import { describe, expect, it } from 'vitest';
import {
  EMPTY_BOOK,
  MAX_LOG_CHARS,
  MAX_LOG_ENTRIES,
  addFavorite,
  appendLog,
  defaultFavoriteName,
  loadBook,
  removeFavorite,
  saveBook,
  storeOverLog,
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

class FullStorage extends FakeStorage {
  constructor(private readonly quota: number) {
    super();
  }
  override setItem(key: string, value: string): void {
    const others = [...this.items].filter(([name]) => name !== key);
    const used = others.reduce((sum, [, stored]) => sum + stored.length, 0);
    if (used + value.length > this.quota) {
      throw new DOMException(`quota ${this.quota} exceeded`, 'QuotaExceededError');
    }
    super.setItem(key, value);
  }
}

const big = (name: string): LogEntry => entry(name + 'x'.repeat(MAX_LOG_CHARS * 0.4));
const favorite = { id: '1', name: 'n', sql: 'select 1' };

describe('size limits', () => {
  it('drops the oldest big statements but keeps favorites and small ones', () => {
    let book = appendLog(addFavorite(EMPTY_BOOK, favorite), entry('small'));
    for (const name of ['a', 'b', 'c']) book = appendLog(book, big(name));
    expect(book.log.map((e) => e.sql[0])).toEqual(['c', 'b', 's']);
    expect(book.favorites).toEqual([favorite]);
  });
  it('leaves out a single statement larger than the whole budget', () => {
    const book = appendLog(appendLog(EMPTY_BOOK, entry('a')), entry('y'.repeat(MAX_LOG_CHARS)));
    expect(book.log).toEqual([entry('a')]);
  });
  it('trims an oversized book on load', () => {
    const store = new FakeStorage();
    saveBook(store, { log: [big('a'), big('b'), big('c')], favorites: [] });
    expect(loadBook(store).log).toHaveLength(2);
  });
  it('saves the favorites and what fits of the history when storage is nearly full', () => {
    const store = new FullStorage(500);
    const log = Array.from({ length: 20 }, (_, i) => entry(`q${i}`));
    expect(saveBook(store, { log, favorites: [favorite] })).toBe(true);
    expect(loadBook(store).favorites).toEqual([favorite]);
    expect(loadBook(store).log[0]?.sql).toBe('q0');
  });
  it('reports, without throwing, when not even the favorites fit', () => {
    expect(saveBook(new FullStorage(5), { log: [], favorites: [favorite] })).toBe(false);
  });
  it('gives up the history to store something more important', () => {
    const store = new FullStorage(300);
    const book = appendLog(EMPTY_BOOK, entry('z'.repeat(150)));
    saveBook(store, book);
    expect(storeOverLog(store, 'tabs', 't'.repeat(200), book)).toBe(true);
    expect(loadBook(store).log).toEqual([]);
    expect(storeOverLog(store, 'tabs', 't'.repeat(400), book)).toBe(false);
  });
});
