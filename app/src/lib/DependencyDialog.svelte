<script lang="ts">
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import type { CatalogObject, DependencyDirection, DependencyNode } from './types';

  interface Props {
    object: CatalogObject;
    connect: () => Promise<string>;
    onclose: () => void;
  }
  let { object, connect, onclose }: Props = $props();

  const DIRECTIONS: DependencyDirection[] = ['used_by', 'depends_on'];

  // svelte-ignore state_referenced_locally
  let direction = $state<DependencyDirection>(DIRECTIONS[0] ?? 'used_by');
  let nodes = $state<DependencyNode[]>([]);
  let loaded = $state(false);
  let error = $state('');
  let latest = 0;

  $effect(() => {
    const wanted = direction;
    const ticket = ++latest;
    loaded = false;
    error = '';
    connect()
      .then((id) => api.dependencyTree(id, object.schema, object.name, wanted))
      .then((found) => {
        if (ticket !== latest) return;
        nodes = found;
        loaded = true;
      })
      .catch((failure) => {
        if (ticket === latest) error = String(failure);
      });
  });
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('dep.aria')}>
  <div class="dialog">
    <h2>{t('dep.title', { name: `${object.schema}.${object.name}` })}</h2>
    <div class="row">
      {#each DIRECTIONS as option (option)}
        <button class:active={direction === option} onclick={() => (direction = option)}>
          {option === 'used_by' ? t('dep.usedBy') : t('dep.dependsOn')}
        </button>
      {/each}
      <span class="grow"></span>
      <button onclick={onclose}>{t('common.close')}</button>
    </div>
    {#if error}<p class="error">{error}</p>{/if}
    {#if loaded && nodes.length === 0}<p class="muted">{t('dep.none')}</p>{/if}
    <ul>
      {#each nodes as node}
        <li style:padding-left="{(node.depth - 1) * 20}px">
          <span class="muted">{node.kind.replace('_', ' ')}</span>
          {node.schema}.{node.name}
        </li>
      {/each}
    </ul>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: var(--sobreposicao);
    display: grid;
    place-items: center;
    z-index: 3;
  }
  .dialog {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    width: min(560px, 90vw);
    max-height: 80vh;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2 {
    margin: 0;
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
  .grow {
    flex: 1;
  }
  .active {
    color: var(--accent-primary);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    overflow: auto;
    font-family: var(--font-code);
  }
  li {
    line-height: var(--row-height);
  }
  .muted {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
