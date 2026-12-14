<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { api } from './api';
  import { createEditor, type EditorHandle } from './editor';
  import ParamsDialog from './ParamsDialog.svelte';
  import SearchPathBar from './SearchPathBar.svelte';
  import { loadableSchemas } from './searchPath';
  import { buildSqlSchema } from './sqlSchema';
  import type { QueryTab } from './tabs';
  import type { ParamValue, QueryOutcome } from './types';
  import VirtualGrid from './VirtualGrid.svelte';

  interface Props {
    tab: QueryTab;
    active: boolean;
    prefix: string;
    onsql: (sql: string) => void;
  }
  let { tab, active, prefix, onsql }: Props = $props();

  let host: HTMLDivElement;
  let editor: EditorHandle | undefined;
  let sessionId: string | undefined;
  let sessionPromise: Promise<string> | undefined;
  let searchPath = $state<string[]>([]);
  let allSchemas = $state<string[]>([]);

  let running = $state(false);
  let error = $state('');
  let outcome = $state<QueryOutcome | null>(null);
  let shownSet = $state(0);
  let asking = $state<{ sql: string; names: string[] } | null>(null);
  let lastValues = $state<Record<string, ParamValue>>({});

  let current = $derived(outcome?.sets[shownSet]);

  onMount(() => {
    // svelte-ignore state_referenced_locally
    editor = createEditor(host, { doc: tab.sql, onChange: onsql, onRun: requestRun });
  });

  onDestroy(() => {
    editor?.destroy();
    if (sessionId) void api.closeSession(sessionId);
  });

  $effect(() => {
    if (!active) return;
    editor?.focus();
    // Connect when the tab is first shown, so restoring five tabs does not open five connections.
    void connect().catch((failure) => (error = String(failure)));
  });

  /** One session per tab, opened once; also loads the schema info the toolbar and autocomplete use. */
  function connect(): Promise<string> {
    sessionPromise ??= openAndLoad().catch((failure) => {
      sessionPromise = undefined;
      throw failure;
    });
    return sessionPromise;
  }

  async function openAndLoad(): Promise<string> {
    const id = await api.openSession(tab.serverId, tab.database);
    sessionId = id;
    [allSchemas, searchPath] = await Promise.all([api.listSchemas(id), api.getSearchPath(id)]);
    await refreshAutocomplete(id);
    return id;
  }

  async function refreshAutocomplete(id: string) {
    const tables = await api.listColumns(id, loadableSchemas(searchPath, allSchemas));
    editor?.setSchema(buildSqlSchema(tables, searchPath));
  }

  async function changeSearchPath(path: string[]) {
    try {
      const id = await connect();
      await api.setSearchPath(id, path);
      searchPath = await api.getSearchPath(id);
      await refreshAutocomplete(id);
    } catch (failure) {
      error = String(failure);
    }
  }

  async function requestRun() {
    const sql = editor?.sqlToRun().trim() ?? '';
    if (running || !sql) return;
    try {
      const names = await api.queryParams(sql, prefix);
      if (names.length > 0) asking = { sql, names };
      else await execute(sql, {});
    } catch (failure) {
      error = String(failure);
    }
  }

  async function execute(sql: string, values: Record<string, ParamValue>) {
    running = true;
    error = '';
    try {
      const id = await connect();
      outcome = await api.runQuery(id, sql, prefix, values);
      shownSet = 0;
    } catch (failure) {
      outcome = null;
      error = String(failure);
    } finally {
      running = false;
    }
  }

  async function runWithValues(values: Record<string, ParamValue>) {
    const pending = asking;
    asking = null;
    lastValues = values;
    if (pending) await execute(pending.sql, values);
  }

  const cancel = () => (sessionId ? api.cancelQuery(sessionId) : Promise.resolve());
</script>

<section class="pane" hidden={!active}>
  <div class="toolbar">
    <button class="primary" onclick={requestRun} disabled={running}>Run</button>
    <button onclick={cancel} disabled={!running}>Cancel</button>
    <SearchPathBar path={searchPath} schemas={allSchemas} onchange={changeSearchPath} />
    <span class="muted status">
      {#if running}Running…{:else if current}
        {outcome?.elapsed_ms} ms · {current.columns.length
          ? `${current.rows.length} rows`
          : `${current.rows_affected} rows affected`}
        {#if current.truncated}
          · showing the first {current.rows.length}{/if}
      {:else}Ctrl+Enter runs the selection, or everything{/if}
    </span>
  </div>
  <div class="editor" bind:this={host}></div>
  {#if error || outcome}
    <div class="results">
      {#if error}
        <pre class="error">{error}</pre>
      {:else if outcome}
        {#if outcome.sets.length > 1}
          <div class="sets">
            {#each outcome.sets as _set, index}
              <button class:active={index === shownSet} onclick={() => (shownSet = index)}>
                Result {index + 1}
              </button>
            {/each}
          </div>
        {/if}
        {#if current && current.columns.length > 0}
          <VirtualGrid columns={current.columns} rows={current.rows} />
        {/if}
      {/if}
    </div>
  {/if}
</section>

{#if asking}
  <ParamsDialog
    names={asking.names}
    initial={lastValues}
    onrun={runWithValues}
    oncancel={() => (asking = null)}
  />
{/if}

<style>
  .pane {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }
  .pane[hidden] {
    display: none;
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-bottom: 1px solid var(--border-subtle);
  }
  .status {
    margin-left: var(--space-3);
  }
  .editor {
    flex: 1;
    min-height: 120px;
    overflow: hidden;
  }
  .results {
    height: 40%;
    min-height: 80px;
    border-top: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .results > :global(.grid) {
    flex: 1;
  }
  .sets {
    display: flex;
    gap: var(--space-1);
    padding: var(--space-1);
  }
  .sets .active {
    border-color: var(--accent-primary);
  }
  .error {
    margin: 0;
    padding: var(--space-3);
    color: var(--danger);
    font-family: var(--font-code);
    white-space: pre-wrap;
    overflow: auto;
  }
</style>
