<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { QueryTab } from './tabs';
  import type { Environment } from './types';

  interface Props {
    tabs: QueryTab[];
    activeId: string | null;
    environmentOf: (tab: QueryTab) => Environment | undefined;
    onactivate: (id: string) => void;
    onclose: (id: string) => void;
    onmove: (id: string, toIndex: number) => void;
  }
  let { tabs, activeId, environmentOf, onactivate, onclose, onmove }: Props = $props();

  let draggingId = $state<string | null>(null);

  function dropOn(targetIndex: number) {
    if (draggingId) onmove(draggingId, targetIndex);
    draggingId = null;
  }
</script>

<div class="bar" role="tablist">
  {#each tabs as tab, index (tab.id)}
    <div
      class="tab"
      class:active={tab.id === activeId}
      class:dragging={tab.id === draggingId}
      role="tab"
      tabindex="0"
      aria-selected={tab.id === activeId}
      draggable="true"
      ondragstart={() => (draggingId = tab.id)}
      ondragend={() => (draggingId = null)}
      ondragover={(event) => event.preventDefault()}
      ondrop={() => dropOn(index)}
      onclick={() => onactivate(tab.id)}
      onkeydown={(event) => event.key === 'Enter' && onactivate(tab.id)}
      onauxclick={(event) => event.button === 1 && onclose(tab.id)}
    >
      <span class="dot {environmentOf(tab) ?? 'none'}" title={environmentOf(tab)}></span>
      <span class="title" title={tab.title}>{tab.title}</span>
      <button
        class="close"
        aria-label={t('tab.close', { title: tab.title })}
        onclick={(event) => {
          event.stopPropagation();
          onclose(tab.id);
        }}
      >
        ×
      </button>
    </div>
  {/each}
</div>

<style>
  .bar {
    display: flex;
    overflow-x: auto;
    background: var(--bg-raised);
    border-bottom: 1px solid var(--border-subtle);
  }
  .tab {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    min-width: 120px;
    max-width: 220px;
    cursor: pointer;
    border-right: 1px solid var(--border-subtle);
    color: var(--text-muted);
  }
  .tab.active {
    background: var(--bg-base);
    color: var(--text-primary);
    box-shadow: inset 0 -2px 0 var(--accent-primary);
  }
  .tab.dragging {
    opacity: 0.4;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex: none;
  }
  .dot.none {
    display: none;
  }
  .dot.dev {
    background: var(--env-dev);
  }
  .dot.staging {
    background: var(--env-staging);
  }
  .dot.prod {
    background: var(--env-prod);
  }
  .title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .close {
    border: 0;
    background: none;
    padding: 0 var(--space-1);
    color: var(--text-muted);
  }
  .close:hover {
    color: var(--danger);
  }
</style>
