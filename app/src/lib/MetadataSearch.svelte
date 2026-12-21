<script lang="ts">
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import ObjectRow from './ObjectRow.svelte';
  import type { ObjectActionId } from './objectActions';
  import type { CatalogObject, MetadataHit } from './types';

  interface Props {
    connect: () => Promise<string>;
    query: string;
    onopen: (object: CatalogObject) => void;
    readOnly: boolean;
    onaction: (id: ObjectActionId, object: CatalogObject) => void;
    /** Bumped after an object changes, to search again. */
    revision: number;
  }
  let { connect, query, onopen, readOnly, onaction, revision }: Props = $props();

  const MIN_CHARS = 2;
  const DEBOUNCE_MS = 250;
  const SERVER_LIMIT = 200;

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
    void revision;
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
  {#if searched}<div class="heading">{t('ob.searchServer')}</div>{/if}
  {#if error}<p class="error">{error}</p>{/if}
  {#if searched && hits.length === 0}<p class="muted">{t('ob.searchNone')}</p>{/if}
  <ul>
    {#each hits as hit (`${hit.schema}.${hit.name}.${hit.kind}.${hit.column ?? ''}`)}
      <li>
        <ObjectRow
          object={{ schema: hit.schema, name: hit.name, kind: hit.kind }}
          label={`${hit.schema}.${hit.name}`}
          detail={hit.column ? t('ob.searchColumn', { column: hit.column }) : undefined}
          {readOnly}
          {onaction}
          {onopen}
          onpick={onopen}
        />
      </li>
    {/each}
  </ul>
  {#if hits.length >= SERVER_LIMIT}<p class="muted">
      {t('ob.searchLimit', { count: SERVER_LIMIT })}
    </p>{/if}
</div>

<style>
  .heading {
    color: var(--text-muted);
    font-size: var(--size-small);
    padding: var(--space-1) var(--space-2);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 30vh;
    overflow: auto;
  }
  .muted {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
