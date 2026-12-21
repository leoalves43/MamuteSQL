<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { CellEdits } from './cellEdits.svelte';
  import { t } from './i18n/index.svelte';
  import PlanView from './PlanView.svelte';
  import type { ResultFiltering } from './resultFiltering.svelte';
  import type { Plan } from './planTree';
  import type { QueryOutcome } from './types';
  import VirtualGrid from './VirtualGrid.svelte';

  interface Props {
    outcome: QueryOutcome;
    plan: Plan | null;
    shownSet: number;
    onshow: (index: number) => void;
    filtering: ResultFiltering;
    /** Buttons that act on the shown result. */
    actions: Snippet;
    edits: CellEdits;
  }
  let { outcome, plan, shownSet, onshow, filtering, actions, edits }: Props = $props();

  let current = $derived(outcome.sets[shownSet]);
</script>

<div class="outcome" class:empty={!plan && !current?.columns.length}>
  {#if outcome.sets.length > 1}
    <div class="sets">
      {#each outcome.sets as _set, index}
        <button class:active={index === shownSet} onclick={() => onshow(index)}>
          {t('out.result', { n: index + 1 })}
        </button>
      {/each}
    </div>
  {/if}
  {#if plan}
    <PlanView {plan} />
  {:else if current && current.columns.length > 0}
    <VirtualGrid
      result={current}
      {filtering}
      {actions}
      {edits}
      filterRefusal={outcome.filter_refusal ?? null}
    />
  {/if}
</div>

<style>
  .outcome {
    display: flex;
    flex-direction: column;
    flex: 1 1 0;
    min-height: 0;
  }
  .outcome.empty {
    flex: 0 0 auto;
  }
  .sets {
    display: flex;
    gap: var(--space-1);
    padding: var(--space-1);
  }
  .sets .active {
    border-color: var(--accent-primary);
  }
</style>
