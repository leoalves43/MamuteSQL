<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();
</script>

<div class="qb-row">
  <h3 class="qb-heading">{t('qb.unions')}</h3>
  <button class="compact" onclick={() => builder.addUnion()}>{t('qb.addUnion')}</button>
</div>
{#each builder.root.unions as part, at (at)}
  <div class="qb-row">
    <span>{t('qb.part', { number: at + 2 })}</span>
    <label class="check">
      <input type="checkbox" bind:checked={part.all} />
      {t('qb.keepRepeated')}
    </label>
    <button class="compact" onclick={() => builder.open('union', String(at + 2), part.design)}>
      {t('qb.edit')}
    </button>
    <button
      class="compact"
      onclick={() => builder.root.unions.splice(at, 1)}
      aria-label={t('qb.remove')}
    >
      ×
    </button>
    {#if builder.mismatched(part.design)}
      <span class="qb-warn">{t('qb.unionColumns')}</span>
    {/if}
  </div>
{/each}
