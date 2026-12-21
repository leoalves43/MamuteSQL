<script lang="ts">
  import DropdownMenu from './DropdownMenu.svelte';
  import { t } from './i18n/index.svelte';
  import type { MenuEntry } from './menu';
  import { actionsFor, type ObjectActionId } from './objectActions';
  import type { CatalogObject } from './types';

  interface Props {
    object: CatalogObject;
    readOnly: boolean;
    onaction: (id: ObjectActionId, object: CatalogObject) => void;
    /** Opens the table window; only tables have one. */
    onopen: (object: CatalogObject) => void;
    /** Shown instead of the bare name, e.g. `schema.name` in the recent list. */
    label?: string;
    /** Muted text after the name, e.g. the column a search matched. */
    detail?: string;
    /** Replaces the click behaviour of the tree: one click does this. */
    onpick?: (object: CatalogObject) => void;
  }
  let { object, readOnly, onaction, onopen, label, detail, onpick }: Props = $props();

  let menu: DropdownMenu | undefined = $state();

  function onContextMenu(event: MouseEvent) {
    event.preventDefault();
    menu?.showAt(event.clientX, event.clientY);
  }

  const LABELS: Record<ObjectActionId, () => string> = {
    ddl: () => t('ob.openDdl'),
    import: () => t('ob.import'),
    edit: () => t('ob.edit'),
    duplicate: () => t('ob.duplicate'),
    rename: () => t('ob.rename'),
    drop: () => t('ob.drop'),
    dependencies: () => t('ob.deps'),
    privileges: () => t('ob.privileges'),
    maintenance: () => t('ob.maintain'),
  };

  const actions = $derived(actionsFor(object.kind, readOnly));
  const entries = $derived<MenuEntry[]>(
    actions.flatMap((action): MenuEntry[] => {
      const item: MenuEntry = {
        kind: 'item',
        id: action.id,
        label: LABELS[action.id](),
        disabled: action.blockedByReadOnly,
        hint: action.blockedByReadOnly ? t('ob.readOnly') : undefined,
        danger: action.id === 'drop',
        onselect: () => onaction(action.id, object),
      };
      return action.id === 'drop' ? [{ kind: 'separator' }, item] : [item];
    }),
  );
  const canOpen = $derived(actions.some((action) => action.id === 'ddl'));
  const isTable = $derived(object.kind === 'table');

  // The full name first: a narrow sidebar cuts it (spec 013, AC93).
  const hint = $derived(
    isTable && !onpick ? t('ob.tableTitle') : canOpen ? t('ob.ddlTitle') : t('ob.noDdl'),
  );

  // A table opens on double click; `detail` 0 is Enter or Space on the focused name.
  function onClick(event: MouseEvent) {
    if (!canOpen) return;
    if (onpick) onpick(object);
    else if (!isTable) onaction('ddl', object);
    else if (event.detail === 0) onopen(object);
  }
</script>

<div class="object" role="presentation" oncontextmenu={onContextMenu}>
  <button
    class="name"
    aria-disabled={!canOpen}
    onclick={onClick}
    ondblclick={() => isTable && !onpick && onopen(object)}
    title={`${label ?? object.name}\n${hint}`}
  >
    {label ?? object.name}
    {#if detail}<span class="detail">· {detail}</span>{/if}
  </button>
  {#if entries.length > 0}
    <DropdownMenu
      bind:this={menu}
      {entries}
      ariaLabel={t('ob.actions', { name: object.name })}
      variant="ghost"
      align="end"
    >
      ⋯
    </DropdownMenu>
  {/if}
</div>

<style>
  .object {
    display: flex;
    align-items: center;
    padding-left: var(--space-5);
    min-width: 0;
  }
  .name {
    flex: 1;
    min-width: 0;
    text-align: left;
    border: 0;
    background: none;
    padding: var(--space-1) var(--space-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name:hover:not([aria-disabled='true']) {
    background: var(--bg-hover);
  }
  .name[aria-disabled='true'],
  .detail {
    color: var(--text-muted);
  }
</style>
