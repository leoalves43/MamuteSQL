import type { Api } from './api';
import type { EditBackend } from './cellEdits.svelte';
import type { ParamValue } from './types';

export interface TabContext {
  serverId: string;
  database: string;
  prefix: string;
  session(): Promise<string>;
  /** The statement behind the visible result. */
  lastRun(): { sql: string; values: Record<string, ParamValue> };
  reload(): Promise<void>;
}

/**
 * Cell editing for one query tab, over the app's API.
 *
 * `new CellEdits(tabEditBackend(api, context))`
 */
export function tabEditBackend(
  api: Pick<Api, 'editInfo' | 'previewEdits' | 'saveEdits'>,
  tab: TabContext,
): EditBackend {
  return {
    describe: async () => {
      const { sql, values } = tab.lastRun();
      return api.editInfo(tab.serverId, await tab.session(), sql, tab.prefix, values);
    },
    preview: (edits) => api.previewEdits(edits),
    save: (edits) => api.saveEdits(tab.serverId, tab.database, edits),
    reload: () => tab.reload(),
  };
}
