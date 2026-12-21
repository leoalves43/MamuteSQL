import type { ObjectKind } from './types';

export interface RecentObject {
  serverId: string;
  database: string;
  schema: string;
  name: string;
  kind: ObjectKind;
}

export const MAX_RECENT = 15;
const STORAGE_KEY = 'mamutesql.recentObjects';

const same = (a: RecentObject, b: RecentObject) =>
  a.serverId === b.serverId &&
  a.database === b.database &&
  a.schema === b.schema &&
  a.name === b.name &&
  a.kind === b.kind;

/** Moves `entry` to the front (no duplicates) and keeps at most MAX_RECENT across all databases. */
export function touchRecent(list: RecentObject[], entry: RecentObject): RecentObject[] {
  return [entry, ...list.filter((item) => !same(item, entry))].slice(0, MAX_RECENT);
}

/** Removes `entry`, after it was renamed or dropped. */
export function forgetRecent(list: RecentObject[], entry: RecentObject): RecentObject[] {
  return list.filter((item) => !same(item, entry));
}

export function recentFor(list: RecentObject[], serverId: string, database: string) {
  return list.filter((item) => item.serverId === serverId && item.database === database);
}

export function loadRecent(storage: Pick<Storage, 'getItem'>): RecentObject[] {
  try {
    const parsed: unknown = JSON.parse(storage.getItem(STORAGE_KEY) ?? '[]');
    return Array.isArray(parsed) ? (parsed as RecentObject[]) : [];
  } catch {
    return [];
  }
}

export function saveRecent(storage: Pick<Storage, 'setItem'>, list: RecentObject[]): void {
  storage.setItem(STORAGE_KEY, JSON.stringify(list));
}
