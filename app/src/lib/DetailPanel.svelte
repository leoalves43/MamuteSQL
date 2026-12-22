<script lang="ts">
  import { childLabel, type MasterDetail } from './detail.svelte';
  import { t } from './i18n/index.svelte';
  import type { Row } from './gridView';
  import VirtualGrid from './VirtualGrid.svelte';

  interface Props {
    detail: MasterDetail;
    /** Opens a table's window on the rows that match `condition`. */
    onopen: (schema: string, table: string, condition: string) => void;
    /** Opens the child table on one row of the panel's grid. */
    onopenrow: (schema: string, table: string, columns: string[], row: Row) => void;
  }
  let { detail, onopen, onopenrow }: Props = $props();

  const link = $derived(detail.children.find((child) => child.name === detail.active));
  const state = $derived(detail.states[detail.active]);
</script>

<div class="panel">
  {#if !detail.hasSelection}
    <p class="muted">{t('dt.none')}</p>
  {:else}
    <div class="tabs" role="tablist">
      {#each detail.children as child (child.name)}
        {@const found = detail.states[child.name]}
        <button
          role="tab"
          aria-selected={child.name === detail.active}
          onclick={() => void detail.activate(child.name)}
        >
          {childLabel(child, detail.children)}
          {#if found?.kind === 'counted'}
            <span class="count">{t('dt.count', { count: found.count })}</span>
          {/if}
        </button>
      {/each}
    </div>
    {#if detail.error}
      <pre class="failure">{detail.error}</pre>
    {:else if state?.kind === 'null'}
      <p class="muted">{t('dt.nullKey')}</p>
    {:else if state?.kind === 'counted' && state.count === 0}
      <p class="muted">{t('dt.noRows')}</p>
    {:else if detail.loadingRows || !detail.rows}
      <p class="muted">{t('dt.loading')}</p>
    {:else if link}
      <p class="muted small">{t('dt.hint')}</p>
      <div class="rows">
        <VirtualGrid
          result={detail.rows}
          onrowopen={(row) =>
            onopenrow(link.child_schema, link.child_table, detail.rows?.columns ?? [], row)}
        />
      </div>
    {/if}
    {#if detail.parentLines.length}
      <div class="parents">
        <span class="muted small">{t('dt.parents')}</span>
        {#each detail.parentLines as line (line.link.name)}
          {#if line.condition}
            {@const condition = line.condition}
            <button
              class="compact"
              title={t('dt.openParent', { table: line.link.parent_table, value: line.shown })}
              onclick={() => onopen(line.link.parent_schema, line.link.parent_table, condition)}
            >
              {line.link.parent_table}: {line.shown}
            </button>
          {:else}
            <span class="muted small">{t('dt.parentNull', { table: line.link.parent_table })}</span>
          {/if}
        {/each}
      </div>
    {/if}
  {/if}
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    height: 100%;
    min-height: 0;
    padding: var(--space-1) var(--space-2);
  }
  .tabs {
    display: flex;
    gap: var(--space-2);
    border-bottom: 1px solid var(--border-subtle);
  }
  [role='tab'] {
    border: 0;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    background: none;
  }
  [role='tab'][aria-selected='true'] {
    border-bottom-color: var(--accent-primary);
  }
  .count {
    color: var(--text-muted);
    font-size: var(--size-small);
  }
  .rows {
    flex: 1 1 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .parents {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
  }
  .small {
    font-size: var(--size-small);
  }
  .failure {
    margin: 0;
    color: var(--cor-erro);
    white-space: pre-wrap;
  }
</style>
