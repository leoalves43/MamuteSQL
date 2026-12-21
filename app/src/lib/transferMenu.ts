// The backup and restore entries, the same wherever a database offers them.
import { t } from './i18n/index.svelte';
import type { MenuEntry } from './menu';
import { askBackup, askRestore } from './transferRequest.svelte';
import type { ServerEntry } from './types';

export function transferEntries(server: ServerEntry, database: string): MenuEntry[] {
  return [
    {
      kind: 'item',
      id: 'backup',
      label: t('bk.backup'),
      onselect: () => askBackup(server, database),
    },
    {
      kind: 'item',
      id: 'restore',
      label: t('bk.restore'),
      disabled: server.read_only,
      onselect: () => askRestore(server, database),
    },
  ];
}
