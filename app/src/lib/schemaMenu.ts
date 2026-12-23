// The menus of the sidebar (a schema's, and Tools), in display order.
import { t } from './i18n/index.svelte';
import type { MenuEntry } from './menu';

export interface SchemaMenuActions {
  build: () => void;
  backup: () => void;
  compare: () => void;
  copyTables: () => void;
  diagram: () => void;
}

const item = (id: string, label: string, onselect: () => void): MenuEntry => ({
  kind: 'item',
  id,
  label,
  onselect,
});

export interface ToolMenuActions {
  instance: () => void;
  roles: () => void;
  configure: () => void;
  compare: () => void;
  monitor: () => void;
}

export function toolMenu(actions: ToolMenuActions): MenuEntry[] {
  return [
    item('instance', t('ob.instance'), actions.instance),
    item('roles', t('ob.roles'), actions.roles),
    item('config', t('sc.menu'), actions.configure),
    item('compare', t('cmp.menu'), actions.compare),
    item('sql-monitor', t('mon.menu'), actions.monitor),
  ];
}

export function schemaMenu(actions: SchemaMenuActions): MenuEntry[] {
  return [
    item('query-builder', t('qb.menu'), actions.build),
    item('backup-schema', t('bk.backupSchema'), actions.backup),
    item('compare-schema', t('cmp.menuSchema'), actions.compare),
    item('copy-tables', t('cp.menu'), actions.copyTables),
    item('er-diagram', t('er.menu'), actions.diagram),
  ];
}
