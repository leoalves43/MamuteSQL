<script lang="ts">
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import { hasDdl } from './objects';
  import type { CatalogObject, MetadataHit } from './types';

  interface Props {
    connect: () => Promise<string>;
    onopen: (object: CatalogObject) => void;
  }
  let { connect, onopen }: Props = $props();

  const MIN_CHARS = 2;
  const DEBOUNCE_MS = 250;
  const SERVER_LIMIT = 200;

  let query = $state('');
  let hits = $state<MetadataHit[]>([]);
  let searched = $state(false);
  let error = $state('');
  let latest = 0;

  async function search(text: string, ticket: number) {
    try {
      const found = await api.searchMetadata(await connect(), text);
      if (ticket !== latest) return; // a newer keystroke superseded this answer
      hits = found;
      searched = true;
      error = '';
    } catch (failure) {
      if (ticket === latest) error = String(failure);
    }
  }

  $effect(() => {
    const text = query.trim();
    const ticket = ++latest;
    if (text.length < MIN_CHARS) {
      hits = [];
      searched = false;
      return;
    }
    const timer = setTimeout(() => void search(text, ticket), DEBOUNCE_MS);
    return () => clearTimeout(timer);
  });
</script>

<div class="search">
  <input
    class="filter"
    type="search"
    placeholder={t('ob.search')}
    aria-label={t('ob.searchAria')}
    bind:value={query}
  />
  {#if error}<p class="error">{error}</p>{/if}
  {#if searched && hits.length === 0}<p class="muted">{t('ob.searchNone')}</p>{/if}
  <ul>
    {#each hits as hit (`${hit.schema}.${hit.name}.${hit.kind}.${hit.column ?? ''}`)}
      <li>
        <button
          disabled={!hasDdl(hit.kind)}
          onclick={() => onopen({ schema: hit.schema, name: hit.name, kind: hit.kind })}
        >
          {hit.schema}.{hit.name}
          {#if hit.column}<span class="muted">
              · {t('ob.searchColumn', { column: hit.column })}
            </span>{/if}
        </button>
      </li>
    {/each}
  </ul>
  {#if hits.length >= SERVER_LIMIT}<p class="muted">
      {t('ob.searchLimit', { count: SERVER_LIMIT })}
    </p>{/if}
</div>

<style>
  .filter {
    width: 100%;
    box-sizing: border-box;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 30vh;
    overflow: auto;
  }
  button {
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    padding: var(--space-1) var(--space-2);
  }
  button:hover:not(:disabled) {
    background: var(--bg-hover);
  }
  .muted {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
