<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { AGGREGATES, OPERATORS } from './queryBuild';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();
  const design = $derived(builder.design);
</script>

{#if design.columns.length > 0}
  <h3>{t('qb.output')}</h3>
  {#each design.columns as column (column.table + '.' + column.column)}
    <div class="row">
      <span class="name">{column.table}.{column.column}</span>
      <select bind:value={column.aggregate} aria-label={t('qb.total')}>
        {#each AGGREGATES as aggregate (aggregate)}
          <option value={aggregate}>{t(`qb.agg.${aggregate || 'none'}`)}</option>
        {/each}
      </select>
      <select bind:value={column.sort} aria-label={t('qb.sort')}>
        <option value="">{t('qb.unsorted')}</option>
        <option value="asc">{t('qb.asc')}</option>
        <option value="desc">{t('qb.desc')}</option>
      </select>
    </div>
  {/each}
{/if}

<div class="row">
  <h3>{t('qb.conditions')}</h3>
  <button class="compact" onclick={() => builder.addCondition()}>{t('qb.addCondition')}</button>
  {#if design.conditions.length > 1}
    <select bind:value={design.matchAny} aria-label={t('qb.match')}>
      <option value={false}>{t('qb.matchAll')}</option>
      <option value={true}>{t('qb.matchAny')}</option>
    </select>
  {/if}
</div>
{#each design.conditions as condition, at (at)}
  <div class="row">
    <select
      bind:value={condition.table}
      onchange={() => (condition.column = builder.columnsOf(condition.table)[0]?.name ?? '')}
      aria-label={t('qb.table')}
    >
      {#each design.tables as table (table.name)}<option>{table.name}</option>{/each}
    </select>
    <select bind:value={condition.column} aria-label={t('qb.column')}>
      {#each builder.columnsOf(condition.table) as column (column.name)}
        <option>{column.name}</option>
      {/each}
    </select>
    <select bind:value={condition.operator} aria-label={t('qb.operator')}>
      {#each OPERATORS as operator (operator)}<option>{operator}</option>{/each}
    </select>
    {#if !condition.operator.startsWith('IS')}
      <input bind:value={condition.value} placeholder={t('qb.value')} aria-label={t('qb.value')} />
    {/if}
    <button
      class="compact"
      onclick={() => design.conditions.splice(at, 1)}
      aria-label={t('qb.remove')}
    >
      ×
    </button>
  </div>
{/each}

<div class="row">
  <label class="check">
    <input type="checkbox" bind:checked={design.distinct} />
    {t('qb.distinct')}
  </label>
  <label>
    {t('qb.limit')}
    <input class="limit" type="number" min="0" bind:value={design.limit} />
  </label>
</div>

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
  .name {
    min-width: 200px;
  }
  .row :global(select),
  .row input:not([type='checkbox']) {
    width: auto;
  }
  .row input.limit {
    width: 7em;
  }
</style>
