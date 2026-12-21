<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { ColumnRequest, TableField } from './types';

  import DropdownMenu from './DropdownMenu.svelte';

  interface Props {
    fields: TableField[];
    readOnly: boolean;
    oncolumn: (request: ColumnRequest) => void;
  }
  let { fields, readOnly, oncolumn }: Props = $props();

  let menu: DropdownMenu | undefined = $state();
  let picked = $state<string | null>(null);
  // A column that was dropped or renamed is no longer picked.
  const selected = $derived(fields.some((field) => field.name === picked) ? picked : null);

  function item(id: 'change' | 'drop', label: string) {
    return {
      kind: 'item' as const,
      id,
      label,
      disabled: readOnly || selected === null,
      danger: id === 'drop',
      onselect: () => selected !== null && oncolumn({ kind: id, column: selected }),
    };
  }
  const entries = $derived([
    {
      kind: 'item' as const,
      id: 'new-column',
      label: t('nc.new'),
      disabled: readOnly,
      onselect: () => oncolumn({ kind: 'add' }),
    },
    item('change', t('cc.change')),
    item('drop', t('cc.drop')),
  ]);

  // On a row the menu is about that column; elsewhere only "new" applies.
  function onContextMenu(event: MouseEvent) {
    event.preventDefault();
    const row = (event.target as Element).closest('tr[data-column]');
    picked = row?.getAttribute('data-column') ?? null;
    menu?.showAt(event.clientX, event.clientY);
  }

  function onRowKey(event: KeyboardEvent, name: string) {
    if (event.key !== 'Enter' && event.key !== ' ') return;
    event.preventDefault();
    picked = name;
  }
</script>

<div class="toolbar">
  <DropdownMenu bind:this={menu} {entries} ariaLabel={t('nc.menu')}>
    {t('nc.menu')} ▾
  </DropdownMenu>
</div>
<div class="scroll" role="presentation" oncontextmenu={onContextMenu}>
  <table>
    <thead>
      <tr>
        <th>{t('tw.name')}</th>
        <th>{t('tw.type')}</th>
        <th>{t('tw.nullable')}</th>
        <th>{t('tw.default')}</th>
        <th>{t('tw.key')}</th>
        <th>{t('tw.comment')}</th>
      </tr>
    </thead>
    <tbody>
      {#each fields as field (field.name)}
        <tr
          data-column={field.name}
          tabindex="0"
          aria-selected={selected === field.name}
          onclick={() => (picked = field.name)}
          onkeydown={(event) => onRowKey(event, field.name)}
        >
          <td>{field.name}</td>
          <td>{field.type_name}</td>
          <td>{field.nullable ? t('tw.yes') : t('tw.no')}</td>
          <td>{field.default ?? ''}</td>
          <td>{field.key_position === null ? '' : t('tw.yes')}</td>
          <td class="comment">{field.comment ?? ''}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  tbody tr[aria-selected='true'] {
    background: var(--bg-hover);
    box-shadow: inset 2px 0 0 var(--cor-destaque);
  }
  .toolbar {
    padding: var(--space-1) var(--space-3);
  }
  .comment {
    white-space: pre-wrap;
    min-width: 16rem;
  }
  .scroll {
    flex: 1;
    overflow: auto;
    min-height: 0;
  }
  table {
    border-collapse: collapse;
    width: 100%;
    font-family: var(--font-code);
    font-size: var(--size-small);
  }
  th,
  td {
    text-align: left;
    padding: var(--space-1) var(--space-3);
    border-bottom: 1px solid var(--border-subtle);
    vertical-align: top;
  }
  th {
    position: sticky;
    top: 0;
    background: var(--bg-raised);
    color: var(--text-muted);
  }
</style>
