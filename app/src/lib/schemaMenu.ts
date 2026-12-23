// The menu of a schema in the sidebar, in display order.
import { t } from './i18n/index.svelte';
import type { MenuEntry } from './menu';

export interface SchemaMenuActions {
  build: () => void;
  backup: () => void;
  compare: () => void;
  copyTables: () => void;
  diagram: () => void;
}

export function schemaMenu(actions: SchemaMenuActions): MenuEntry[] {
  const item = (id: string, label: string, onselect: () => void): MenuEntry => ({
    kind: 'item',
    id,
    label,
    onselect,
  });
  return [
    item('query-builder', t('qb.menu'), actions.build),
    item('backup-schema', t('bk.backupSchema'), actions.backup),
    item('compare-schema', t('cmp.menuSchema'), actions.compare),
    item('copy-tables', t('cp.menu'), actions.copyTables),
    item('er-diagram', t('er.menu'), actions.diagram),
  ];
}
