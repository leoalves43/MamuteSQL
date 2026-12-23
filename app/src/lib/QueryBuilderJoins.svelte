<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { JOIN_KINDS } from './queryDesign';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();

  const earlier = (index: number) => builder.design.tables.slice(0, index);
</script>

{#if builder.design.tables.length > 1}
  <h3 class="qb-heading">{t('qb.joins')}</h3>
{/if}
{#each builder.design.tables as table, index (table.alias)}
  {#if index > 0}
    <div class="qb-row">
      <strong>{table.alias}</strong>
      <select bind:value={table.kind} aria-label={t('qb.joinKind', { name: table.alias })}>
        {#each JOIN_KINDS as kind (kind)}<option value={kind}>{t(`qb.${kind}`)}</option>{/each}
      </select>
      <button class="compact" onclick={() => builder.addPair(index)}>{t('qb.addPair')}</button>
      {#if table.on.length === 0}<span class="qb-warn">{t('qb.cross')}</span>{/if}
    </div>
    {#each table.on as pair, at (at)}
      <div class="qb-row qb-pair">
        <select
          bind:value={pair.other.table}
          onchange={() => (pair.other.column = builder.columnsOf(pair.other.table)[0]?.name ?? '')}
          aria-label={t('qb.table')}
        >
          {#each earlier(index) as other (other.alias)}<option>{other.alias}</option>{/each}
        </select>
        <select bind:value={pair.other.column} aria-label={t('qb.column')}>
          {#each builder.columnsOf(pair.other.table) as column (column.name)}
            <option>{column.name}</option>
          {/each}
        </select>
        <span>=</span>
        <span>{table.alias}.</span>
        <select bind:value={pair.column} aria-label={t('qb.column')}>
          {#each builder.columnsOf(table.alias) as column (column.name)}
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
