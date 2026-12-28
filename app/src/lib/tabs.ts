// Pure tab-strip state: every function returns a new state, so it is trivial to test and persist.
export interface QueryTab {
  id: string;
  title: string;
  sql: string;
  serverId: string;
  database: string;
  /** Set on a table window; such tabs are not restored after a restart. */
  table?: { schema: string; name: string; condition?: string };
}

export interface TabsState {
  tabs: QueryTab[];
  activeId: string | null;
}

export const emptyTabs: TabsState = { tabs: [], activeId: null };

/** Like a browser: a new tab goes last and becomes active. */
export function addTab(state: TabsState, tab: QueryTab): TabsState {
  return { tabs: [...state.tabs, tab], activeId: tab.id };
}

/** The query tab to focus for a click on the tree: the active one if it is of `database`, else the first. */
export function findTabFor(
  state: TabsState,
  serverId: string,
  database: string,
): QueryTab | undefined {
  const open = state.tabs.filter(
    (tab) => !tab.table && tab.serverId === serverId && tab.database === database,
  );
  return open.find((tab) => tab.id === state.activeId) ?? open[0];
}

/** The window already open on this table, so it is focused instead of duplicated. */
export function findTableTab(
  state: TabsState,
  serverId: string,
  database: string,
  schema: string,
  name: string,
): QueryTab | undefined {
  return state.tabs.find(
    (tab) =>
      tab.serverId === serverId &&
      tab.database === database &&
      tab.table?.schema === schema &&
      tab.table.name === name,
  );
}

/** Closing the active tab activates its right neighbour, else its left one. */

export function closeTab(state: TabsState, id: string): TabsState {
  const index = state.tabs.findIndex((tab) => tab.id === id);
  if (index < 0) return state;
  const tabs = state.tabs.filter((tab) => tab.id !== id);
  if (state.activeId !== id) return { tabs, activeId: state.activeId };
  const neighbour = tabs[index] ?? tabs[index - 1];
  return { tabs, activeId: neighbour?.id ?? null };
}

export function activateTab(state: TabsState, id: string): TabsState {
  return state.tabs.some((tab) => tab.id === id) ? { ...state, activeId: id } : state;
}

/** Moves tab `id` so it ends up at `toIndex` (clamped) in the resulting order. */
export function moveTab(state: TabsState, id: string, toIndex: number): TabsState {
  const from = state.tabs.findIndex((tab) => tab.id === id);
  if (from < 0) return state;
  const tabs = [...state.tabs];
  const [moved] = tabs.splice(from, 1);
  if (!moved) return state;
  tabs.splice(Math.max(0, Math.min(toIndex, tabs.length)), 0, moved);
  return { ...state, tabs };
}

export function setSql(state: TabsState, id: string, sql: string): TabsState {
  return { ...state, tabs: state.tabs.map((tab) => (tab.id === id ? { ...tab, sql } : tab)) };
}

/** "Geo Producao", then "Geo Producao 2", ...: the first one free, so two tabs never share a name. */
export function nextTitle(state: TabsState, base: string): string {
  const used = new Set(state.tabs.map((tab) => tab.title));
  if (!used.has(base)) return base;
  let number = 2;
  while (used.has(`${base} ${number}`)) number++;
  return `${base} ${number}`;
}

/** A blank name keeps the old one. */
export function renameTab(state: TabsState, id: string, title: string): TabsState {
  const name = title.trim();
  if (!name) return state;
  const tabs = state.tabs.map((tab) => (tab.id === id ? { ...tab, title: name } : tab));
  return { ...state, tabs };
}

/** The query tabs of the same database as `of`, itself included; table windows are not queries. */
export function queryTabIds(state: TabsState, of: QueryTab): string[] {
  return state.tabs
    .filter((tab) => !tab.table && tab.serverId === of.serverId && tab.database === of.database)
    .map((tab) => tab.id);
}

export function serializeTabs(state: TabsState): string {
  return JSON.stringify({ ...state, tabs: state.tabs.filter((tab) => !tab.table) });
}

const isTab = (value: unknown): value is QueryTab => {
  const tab = value as Partial<QueryTab> | null;
  return ['id', 'title', 'sql', 'serverId', 'database'].every(
    (key) => typeof tab?.[key as keyof QueryTab] === 'string',
  );
};

/** Anything unreadable (first run, corrupt storage) yields an empty strip, never an exception. */
export function deserializeTabs(text: string | null): TabsState {
  try {
    const parsed = JSON.parse(text ?? '') as { tabs?: unknown; activeId?: unknown };
    const tabs = Array.isArray(parsed.tabs) ? parsed.tabs.filter(isTab) : [];
    const active = tabs.find((tab) => tab.id === parsed.activeId) ?? tabs[0];
    return { tabs, activeId: active?.id ?? null };
  } catch {
    return emptyTabs;
  }
}
