<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { Plan, PlanNode } from './planTree';

  interface Props {
    plan: Plan;
  }
  let { plan }: Props = $props();

  const fixed = (value: number) => value.toFixed(value < 10 ? 2 : 0);
</script>

{#snippet node(item: PlanNode, depth: number)}
  <div class="node" style:padding-left="{depth * 20}px">
    <span class="bar" style:width="{Math.max(2, item.costShare * 100)}px"></span>
    <strong>{item.label}</strong>
    <span class="meta">
      {t('plan.cost', { cost: fixed(item.totalCost), rows: item.estimatedRows })}
      {#if item.actualMs !== null}
        · {t('plan.actual', {
          ms: fixed(item.actualMs),
          loops: item.loops ?? 1,
          rows: item.actualRows ?? 0,
        })}{/if}
    </span>
  </div>
  {#each item.children as child}{@render node(child, depth + 1)}{/each}
{/snippet}

<div class="plan" role="tree" aria-label={t('plan.aria')}>
  {@render node(plan.root, 0)}
  <p class="meta">
    {#if plan.planningMs !== null}{t('plan.planning', { ms: fixed(plan.planningMs) })}{/if}
    {#if plan.executionMs !== null}
      · {t('plan.execution', { ms: fixed(plan.executionMs) })}{/if}
  </p>
</div>

<style>
  .plan {
    flex: 1 1 0;
    min-height: 0;
    overflow: auto;
    padding: var(--space-2);
    font-family: var(--font-code);
  }
  .node {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    line-height: var(--row-height);
    white-space: nowrap;
  }
  .bar {
    flex: none;
    height: 6px;
    max-width: 100px;
    background: var(--accent-primary);
    border-radius: var(--radius-sm);
  }
  .meta {
    color: var(--text-muted);
  }
</style>
