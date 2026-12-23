<script lang="ts">
  import { t } from './i18n/index.svelte';
  import QueryBuilderCondition from './QueryBuilderCondition.svelte';
  import QueryBuilderTotals from './QueryBuilderTotals.svelte';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();
  const design = $derived(builder.design);
</script>

<div class="qb-row">
  <h3 class="qb-heading">{t('qb.conditions')}</h3>
  <button class="compact" onclick={() => builder.addCondition()}>{t('qb.addCondition')}</button>
  {#if design.conditions.length + design.having.length > 1}
    <select bind:value={design.matchAny} aria-label={t('qb.match')}>
      <option value={false}>{t('qb.matchAll')}</option>
      <option value={true}>{t('qb.matchAny')}</option>
    </select>
  {/if}
</div>
{#each design.conditions as condition, at (at)}
  <QueryBuilderCondition {builder} {condition} onremove={() => design.conditions.splice(at, 1)} />
{/each}

<QueryBuilderTotals {builder} />

<div class="qb-row">
  <label class="check">
    <input type="checkbox" bind:checked={design.distinct} />
    {t('qb.distinct')}
  </label>
  {#if builder.step !== 'union'}
    <label>
      {t('qb.limit')}
      <input class="qb-number" type="number" min="0" bind:value={design.limit} />
    </label>
  {/if}
</div>
