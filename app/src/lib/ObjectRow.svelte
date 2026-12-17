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
  }
  let { object, readOnly, onaction, onopen }: Props = $props();

  const LABELS: Record<ObjectActionId, () => string> = {
    ddl: () => t('ob.openDdl'),
    import: () => t('ob.import'),
    edit: () => t('ob.edit'),
    duplicate: () => t('ob.duplicate'),
    dependencies: () => t('ob.deps'),
    privileges: () => t('ob.privileges'),
    maintenance: () => t('ob.maintain'),
  };

  const actions = $derived(actionsFor(object.kind, readOnly));
  const entries = $derived<MenuEntry[]>(
    actions.map((action) => ({
      kind: 'item',
      id: action.id,
      label: LABELS[action.id](),
      disabled: action.blockedByReadOnly,
      hint: action.blockedByReadOnly ? t('mt.readOnly') : undefined,
      onselect: () => onaction(action.id, object),
    })),
  );
  const canOpen = $derived(actions.some((action) => action.id === 'ddl'));
  const isTable = $derived(object.kind === 'table');

  // A table opens on double click; `detail` 0 is Enter or Space on the focused name.
  function onClick(event: MouseEvent) {
    if (!isTable) onaction('ddl', object);
    else if (event.detail === 0) onopen(object);
  }
</script>

<div class="object">
  <button
    class="name"
    disabled={!canOpen}
    onclick={onClick}
    ondblclick={() => isTable && onopen(object)}
    title={isTable ? t('ob.tableTitle') : canOpen ? t('ob.ddlTitle') : t('ob.noDdl')}
  >
    {object.name}
  </button>
  {#if entries.length > 0}
    <DropdownMenu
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
  .name:hover:not(:disabled) {
    background: var(--bg-hover);
  }
  .name:disabled {
    color: var(--text-muted);
  }
</style>
