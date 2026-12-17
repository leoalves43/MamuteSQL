<script lang="ts">
  import type { Snippet } from 'svelte';
  import { t } from './i18n/index.svelte';
  import { isEmptyFilter } from './resultFilter';
  import type { ResultFiltering } from './resultFiltering.svelte';

  interface Props {
    filtering: ResultFiltering;
    /** Why this result cannot be filtered; null when it can. */
    refusal: string | null;
    actions?: Snippet;
  }
  let { filtering, refusal, actions }: Props = $props();

  function onKey(event: KeyboardEvent) {
    if (event.key === 'Enter') void filtering.submitCondition();
  }
</script>

<div class="tools">
  <input
    type="text"
    spellcheck="false"
    autocapitalize="off"
    placeholder={refusal ?? t('filter.condition')}
    title={refusal}
    aria-label={t('filter.aria')}
    disabled={refusal !== null}
    readonly={filtering.busy || filtering.locked}
    bind:value={filtering.draft}
    onkeydown={onKey}
  />
  {#if filtering.busy}
    <span class="muted">{t('filter.running')}</span>
  {:else if filtering.set}
    <span class="muted">{t('filter.count', { count: filtering.set.rows.length })}</span>
  {/if}
  {#if !isEmptyFilter(filtering.applied)}
    <button
      class="compact"
      onclick={() => filtering.clear()}
      disabled={filtering.busy || filtering.locked}
    >
      {t('filter.clear')}
    </button>
  {/if}
  {@render actions?.()}
</div>
{#if filtering.error}<pre class="failure">{filtering.error}</pre>{/if}

<style>
  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    background: var(--bg-raised);
    border-bottom: 1px solid var(--border-subtle);
  }
  input {
    flex: 1;
    font-family: var(--font-code);
    padding-block: var(--space-1);
  }
  .tools :global(button) {
    white-space: nowrap;
  }
  .failure {
    margin: 0;
    padding: var(--space-1) var(--space-2);
    color: var(--cor-erro);
    white-space: pre-wrap;
    max-height: 6em;
    overflow: auto;
  }
</style>
