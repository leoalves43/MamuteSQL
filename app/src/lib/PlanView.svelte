<script lang="ts">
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
      cost {fixed(item.totalCost)} · est. {item.estimatedRows} rows
      {#if item.actualMs !== null}
        · actual {fixed(item.actualMs)} ms × {item.loops ?? 1}, {item.actualRows ?? 0} rows{/if}
    </span>
  </div>
  {#each item.children as child}{@render node(child, depth + 1)}{/each}
{/snippet}

<div class="plan" role="tree" aria-label="Query plan">
  {@render node(plan.root, 0)}
  <p class="meta">
    {#if plan.planningMs !== null}Planning {fixed(plan.planningMs)} ms{/if}
    {#if plan.executionMs !== null}
      · Execution {fixed(plan.executionMs)} ms{/if}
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
