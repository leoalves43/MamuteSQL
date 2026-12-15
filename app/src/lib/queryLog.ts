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
const STORAGE_KEY = 'mamutesql.queryBook';

export const EMPTY_BOOK: QueryBook = { log: [], favorites: [] };

/** Newest first, capped; re-running the same text back to back replaces the entry instead of stacking. */
export function appendLog(book: QueryBook, entry: LogEntry): QueryBook {
  const rest = book.log[0]?.sql === entry.sql ? book.log.slice(1) : book.log;
  return { ...book, log: [entry, ...rest].slice(0, MAX_LOG_ENTRIES) };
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
    return { log: parsed.log ?? [], favorites: parsed.favorites ?? [] };
  } catch {
    return EMPTY_BOOK;
  }
}

export function saveBook(storage: Pick<Storage, 'setItem'>, book: QueryBook): void {
  storage.setItem(STORAGE_KEY, JSON.stringify(book));
}
