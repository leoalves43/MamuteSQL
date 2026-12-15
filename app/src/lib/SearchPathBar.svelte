<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { pathLabel, promoteSchema, removeSchema } from './searchPath';

  interface Props {
    path: string[];
    schemas: string[];
    onchange: (path: string[]) => void;
  }
  let { path, schemas, onchange }: Props = $props();

  let open = $state(false);

  function choose(schema: string) {
    open = false;
    onchange(promoteSchema(path, schema));
  }
</script>

<div class="picker">
  <button onclick={() => (open = !open)} aria-expanded={open} title="search_path">
    {t('sp.label', { path: pathLabel(path) })} ▾
  </button>
  {#if open}
    <button class="backdrop" aria-label={t('sp.closeAria')} onclick={() => (open = false)}></button>
    <div class="menu" role="menu">
      {#if path.length > 0}
        <p class="muted heading">{t('sp.inPath')}</p>
        {#each path as schema (schema)}
          <div class="chip">
            <span>{schema}</span>
            <button
              aria-label={t('sp.remove', { schema })}
              onclick={() => onchange(removeSchema(path, schema))}
            >
              ×
            </button>
          </div>
        {/each}
      {/if}
      <p class="muted heading">{t('sp.makeCurrent')}</p>
      {#each schemas as schema (schema)}
        <button class="item" role="menuitem" onclick={() => choose(schema)}>{schema}</button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
  }
  .backdrop {
    position: fixed;
    inset: 0;
    background: none;
    border: 0;
    cursor: default;
  }
  .menu {
    position: absolute;
    top: 100%;
    left: 0;
    z-index: 2;
    min-width: 220px;
    max-height: 320px;
    overflow: auto;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-2);
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .heading {
    margin: var(--space-1) 0 0;
    font-size: 11px;
  }
  .chip {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 var(--space-2);
  }
  .chip button {
    border: 0;
    background: none;
    padding: 0 var(--space-1);
    color: var(--text-muted);
  }
  .item {
    text-align: left;
    border: 0;
    background: none;
  }
  .item:hover {
    background: var(--bg-hover);
  }
</style>
