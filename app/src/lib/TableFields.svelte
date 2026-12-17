<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { TableField } from './types';

  interface Props {
    fields: TableField[];
  }
  let { fields }: Props = $props();
</script>

<div class="scroll">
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
          <td>{field.comment ?? ''}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .scroll {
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
