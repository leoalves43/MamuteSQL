<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { TableField } from './types';

  import DropdownMenu from './DropdownMenu.svelte';

  interface Props {
    fields: TableField[];
    readOnly: boolean;
    onnewcolumn: () => void;
  }
  let { fields, readOnly, onnewcolumn }: Props = $props();

  let menu: DropdownMenu | undefined = $state();
  const entries = $derived([
    {
      kind: 'item' as const,
      id: 'new-column',
      label: t('nc.new'),
      disabled: readOnly,
      onselect: onnewcolumn,
    },
  ]);

  function onContextMenu(event: MouseEvent) {
    event.preventDefault();
    menu?.showAt(event.clientX, event.clientY);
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
        <tr>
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
