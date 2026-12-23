<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { AGGREGATES, COMPARISONS } from './queryDesign';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();
  const design = $derived(builder.design);
</script>

<div class="qb-row">
  <h3 class="qb-heading">{t('qb.having')}</h3>
  <button class="compact" onclick={() => builder.addTotal()}>{t('qb.addTotal')}</button>
  {#if design.having.length > 0 && design.columns.length === 0}
    <span class="qb-warn">{t('qb.havingNeedsColumns')}</span>
  {/if}
</div>
{#each design.having as total, at (at)}
  <div class="qb-row">
    <select bind:value={total.aggregate} aria-label={t('qb.total')}>
      {#each AGGREGATES.filter(Boolean) as aggregate (aggregate)}
        <option value={aggregate}>{t(`qb.agg.${aggregate || 'none'}`)}</option>
      {/each}
    </select>
    <select
      bind:value={total.table}
      onchange={() => (total.column = builder.columnsOf(total.table)[0]?.name ?? '')}
      aria-label={t('qb.table')}
    >
      {#each design.tables as table (table.alias)}<option>{table.alias}</option>{/each}
    </select>
    <select bind:value={total.column} aria-label={t('qb.column')}>
      {#each builder.columnsOf(total.table) as column (column.name)}
        <option>{column.name}</option>
      {/each}
    </select>
    <select bind:value={total.operator} aria-label={t('qb.operator')}>
      {#each COMPARISONS as operator (operator)}<option>{operator}</option>{/each}
    </select>
    <input bind:value={total.value} placeholder={t('qb.value')} aria-label={t('qb.value')} />
    <button class="compact" onclick={() => design.having.splice(at, 1)} aria-label={t('qb.remove')}>
      ×
    </button>
  </div>
{/each}
