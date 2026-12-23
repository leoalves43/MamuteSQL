<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { AGGREGATES, COLUMN_FUNCTIONS } from './queryDesign';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();
  const columns = $derived(builder.design.columns);
</script>

{#if columns.length > 0}
  <h3 class="qb-heading">{t('qb.output')}</h3>
  {#each columns as column (column.table + '.' + column.column)}
    <div class="qb-row">
      <span class="qb-name">{column.table}.{column.column}</span>
      <select
        value={column.func ?? ''}
        onchange={(event) => (column.func = event.currentTarget.value as typeof column.func)}
        aria-label={t('qb.function')}
      >
        {#each COLUMN_FUNCTIONS as func (func)}
          <option value={func}>{t(`qb.fn.${func || 'none'}`)}</option>
        {/each}
      </select>
      {#if column.func === 'coalesce'}
        <input
          bind:value={column.fallback}
          placeholder={t('qb.value')}
          aria-label={t('qb.fn.coalesce')}
        />
      {/if}
      <select bind:value={column.aggregate} aria-label={t('qb.total')}>
        {#each AGGREGATES as aggregate (aggregate)}
          <option value={aggregate}>{t(`qb.agg.${aggregate || 'none'}`)}</option>
        {/each}
      </select>
      <!-- A part of a union is not ordered by itself. -->
      {#if builder.step !== 'union'}
        <select bind:value={column.sort} aria-label={t('qb.sort')}>
          <option value="">{t('qb.unsorted')}</option>
          <option value="asc">{t('qb.asc')}</option>
          <option value="desc">{t('qb.desc')}</option>
        </select>
      {/if}
    </div>
  {/each}
{/if}
