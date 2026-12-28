export interface LogEntry {
  sql: string;
  at: number; // epoch ms
  elapsedMs: number;
  ok: boolean;
}

export interface Favorite {
  id: string;
  name: string;
  sql: string;
}

export interface QueryBook {
  log: LogEntry[];
  favorites: Favorite[];
}

export const MAX_LOG_ENTRIES = 200;
/** localStorage holds about 5M characters for all keys together; the history takes at most this. */
export const MAX_LOG_CHARS = 2_000_000;
const STORAGE_KEY = 'mamutesql.queryBook';

export const EMPTY_BOOK: QueryBook = { log: [], favorites: [] };

/** Keeps the newest entries that fit. One too big is left out whole: cut SQL must never be re-run. */
function fitLog(log: LogEntry[]): LogEntry[] {
  let used = 0;
  return log.slice(0, MAX_LOG_ENTRIES).filter((entry) => {
    const size = JSON.stringify(entry).length;
    if (used + size > MAX_LOG_CHARS) return false;
    used += size;
    return true;
  });
}

/** Newest first, capped; re-running the same text back to back replaces the entry instead of stacking. */
export function appendLog(book: QueryBook, entry: LogEntry): QueryBook {
  const rest = book.log[0]?.sql === entry.sql ? book.log.slice(1) : book.log;
  return { ...book, log: fitLog([entry, ...rest]) };
}

export function addFavorite(book: QueryBook, favorite: Favorite): QueryBook {
  if (book.favorites.some((existing) => existing.sql === favorite.sql)) return book;
  return { ...book, favorites: [...book.favorites, favorite] };
}

export function removeFavorite(book: QueryBook, id: string): QueryBook {
  return { ...book, favorites: book.favorites.filter((favorite) => favorite.id !== id) };
}

/** First line of the statement, trimmed to 40 chars: a sensible default favorite name. */
export function defaultFavoriteName(sql: string): string {
  const line = sql.trim().split('\n')[0] ?? '';
  return line.length > 40 ? `${line.slice(0, 39)}…` : line;
}

export function loadBook(storage: Pick<Storage, 'getItem'>): QueryBook {
  const raw = storage.getItem(STORAGE_KEY);
  if (raw === null) return EMPTY_BOOK;
  try {
    const parsed = JSON.parse(raw) as Partial<QueryBook>;
    // Books saved before the size cap can fill the whole quota.
    return { log: fitLog(parsed.log ?? []), favorites: parsed.favorites ?? [] };
  } catch {
    return EMPTY_BOOK;
  }
}

/**
 * Drops old history until the storage takes the book; favorites are never dropped.
 * Returns false, without throwing, when not even the favorites fit.
 *
 * if (!saveBook(localStorage, book)) warnFavoritesNotSaved();
 */
export function saveBook(storage: Pick<Storage, 'setItem'>, book: QueryBook): boolean {
  for (let kept = book.log.length; ; kept = Math.floor(kept / 2)) {
    const smaller = { ...book, log: book.log.slice(0, kept) };
    if (tryStore(storage, STORAGE_KEY, JSON.stringify(smaller))) return true;
    if (kept === 0) return false;
  }
}

/**
 * Stores a value that matters more than the history, giving up the history if space runs out.
 *
 * storeOverLog(localStorage, 'mamutesql.tabs', snapshot, book);
 */
export function storeOverLog(
  storage: Pick<Storage, 'setItem'>,
  key: string,
  value: string,
  book: QueryBook,
): boolean {
  if (tryStore(storage, key, value)) return true;
  saveBook(storage, { ...book, log: [] });
  return tryStore(storage, key, value);
}

function tryStore(storage: Pick<Storage, 'setItem'>, key: string, value: string): boolean {
  try {
    storage.setItem(key, value);
    return true;
  } catch (failure) {
    if (failure instanceof DOMException && failure.name === 'QuotaExceededError') return false;
    throw failure;
  }
}
