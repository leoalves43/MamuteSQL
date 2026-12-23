<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { needsSubquery, OPERATORS, type Condition, type Operator } from './queryDesign';
  import type { Comparand, QueryBuilder } from './queryBuilder.svelte';

  interface Props {
    builder: QueryBuilder;
    condition: Condition;
    onremove: () => void;
  }
  let { builder, condition, onremove }: Props = $props();

  const exists = $derived(condition.operator.endsWith('EXISTS'));
  const comparand = $derived<Comparand>(
    condition.sub ? 'subquery' : condition.outer ? 'outer' : 'value',
  );
  const label = $derived(
    exists ? condition.operator : `${condition.table}.${condition.column} ${condition.operator}`,
  );
</script>

<div class="qb-row">
  {#if !exists}
    <select
      bind:value={condition.table}
      onchange={() => (condition.column = builder.columnsOf(condition.table)[0]?.name ?? '')}
      aria-label={t('qb.table')}
    >
      {#each builder.design.tables as table (table.alias)}<option>{table.alias}</option>{/each}
    </select>
    <select bind:value={condition.column} aria-label={t('qb.column')}>
      {#each builder.columnsOf(condition.table) as column (column.name)}
        <option>{column.name}</option>
      {/each}
    </select>
  {/if}
  <select
    value={condition.operator}
    onchange={(event) => builder.setOperator(condition, event.currentTarget.value as Operator)}
    aria-label={t('qb.operator')}
  >
    {#each OPERATORS as operator (operator)}<option>{operator}</option>{/each}
  </select>
  {#if !condition.operator.startsWith('IS') && !needsSubquery(condition.operator)}
    <select
      value={comparand}
      onchange={(event) => builder.compareWith(condition, event.currentTarget.value as Comparand)}
      aria-label={t('qb.compareWith')}
    >
      <option value="value">{t('qb.withValue')}</option>
      <option value="subquery">{t('qb.withSubquery')}</option>
      {#if builder.outerSources.length > 0}
        <option value="outer">{t('qb.withOuter')}</option>
      {/if}
    </select>
  {/if}
  {#if condition.sub}
    <button class="compact" onclick={() => builder.open('condition', label, condition.sub!)}>
      {t('qb.editSubquery')}
    </button>
    {#if condition.sub.tables.length === 0}
      <span class="qb-warn">{t('qb.emptySubquery')}</span>
    {:else if !exists && condition.sub.columns.length !== 1}
      <span class="qb-warn">{t('qb.oneColumn')}</span>
    {/if}
  {:else if condition.outer}
    <select
      bind:value={condition.outer.table}
      onchange={() =>
        (condition.outer!.column = builder.columnsOf(condition.outer!.table)[0]?.name ?? '')}
      aria-label={t('qb.table')}
    >
      {#each builder.outerSources as table (table.alias)}<option>{table.alias}</option>{/each}
    </select>
    <select bind:value={condition.outer.column} aria-label={t('qb.column')}>
      {#each builder.columnsOf(condition.outer.table) as column (column.name)}
        <option>{column.name}</option>
      {/each}
    </select>
  {:else if !condition.operator.startsWith('IS')}
    <input bind:value={condition.value} placeholder={t('qb.value')} aria-label={t('qb.value')} />
  {/if}
  <button class="compact" onclick={onremove} aria-label={t('qb.remove')}>×</button>
</div>
