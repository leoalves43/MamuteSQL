<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();

  const earlier = (index: number) => builder.design.tables.slice(0, index);
</script>

{#if builder.design.tables.length > 1}
  <h3>{t('qb.joins')}</h3>
{/if}
{#each builder.design.tables as table, index (table.name)}
  {#if index > 0}
    <div class="row">
      <strong>{table.name}</strong>
      <select bind:value={table.kind} aria-label={t('qb.joinKind', { name: table.name })}>
        <option value="inner">{t('qb.inner')}</option>
        <option value="left">{t('qb.left')}</option>
      </select>
      <button class="compact" onclick={() => builder.addPair(index)}>{t('qb.addPair')}</button>
      {#if table.on.length === 0}<span class="warn">{t('qb.cross')}</span>{/if}
    </div>
    {#each table.on as pair, at (at)}
      <div class="row pair">
        <select
          bind:value={pair.other.table}
          onchange={() => (pair.other.column = builder.columnsOf(pair.other.table)[0]?.name ?? '')}
          aria-label={t('qb.table')}
        >
          {#each earlier(index) as other (other.name)}<option>{other.name}</option>{/each}
        </select>
        <select bind:value={pair.other.column} aria-label={t('qb.column')}>
          {#each builder.columnsOf(pair.other.table) as column (column.name)}
            <option>{column.name}</option>
          {/each}
        </select>
        <span>=</span>
        <span>{table.name}.</span>
        <select bind:value={pair.column} aria-label={t('qb.column')}>
          {#each builder.columnsOf(table.name) as column (column.name)}
            <option>{column.name}</option>
          {/each}
        </select>
        <button class="compact" onclick={() => table.on.splice(at, 1)} aria-label={t('qb.remove')}>
          ×
        </button>
      </div>
    {/each}
  {/if}
{/each}

<style>
  h3 {
    margin: 0;
  }
  .row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .pair {
    padding-left: var(--space-4);
  }
  .warn {
    color: var(--cor-atencao);
  }
  .row :global(select) {
    width: auto;
  }
</style>
