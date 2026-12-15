<script lang="ts">
  import { LOCALES, language, t, type Locale } from './lib/i18n/index.svelte';
  import { onMount } from 'svelte';
  import { api } from './lib/api';
  import ConnectionDialog from './lib/ConnectionDialog.svelte';
  import KeymapDialog from './lib/KeymapDialog.svelte';
  import SettingsDialog from './lib/SettingsDialog.svelte';
  import HistoryDialog from './lib/HistoryDialog.svelte';
  import {
    addFavorite,
    appendLog,
    loadBook,
    removeFavorite,
    saveBook,
    type LogEntry,
    type QueryBook,
  } from './lib/queryLog';
  import { loadKeybindings, saveKeybindings, type Keybindings } from './lib/keymap';
  import {
    buildServer,
    databaseLabel,
    emptyForm,
    formFromServer,
    serverLabel,
    type ConnectionForm,
  } from './lib/connectionForm';
  import ObjectBrowser from './lib/ObjectBrowser.svelte';
  import QueryTab from './lib/QueryTab.svelte';
  import ServerTree from './lib/ServerTree.svelte';
  import TabBar from './lib/TabBar.svelte';
  import {
    activateTab,
    addTab,
    closeTab,
    deserializeTabs,
    moveTab,
    nextTitle,
    serializeTabs,
    setSql,
    emptyTabs,
    type TabsState,
  } from './lib/tabs';
  import type { DatabaseEntry, ServerEntry } from './lib/types';

  interface Editing {
    form: ConnectionForm;
    isSaved: boolean;
  }

  let servers = $state<ServerEntry[]>([]);
  let editing = $state<Editing | null>(null);
  let selected = $state<{ server: ServerEntry; database: DatabaseEntry } | null>(null);
  let loadError = $state('');
  let tabsState = $state<TabsState>(emptyTabs);
  let tabsLoaded = false;

  const TABS_KEY = 'mamutesql.tabs';
  // Fixed for now; becomes a preference (default ':') in a later task.
  const PARAM_PREFIX = ':';
  let keys = $state<Keybindings>(loadKeybindings(localStorage));
  let editingKeys = $state(false);
  let transferringSettings = $state(false);
  let book = $state<QueryBook>(loadBook(localStorage));
  let historyOpen = $state(false);

  function updateBook(next: QueryBook) {
    book = next;
    saveBook(localStorage, next);
  }

  const logRun = (entry: LogEntry) => updateBook(appendLog(book, entry));

  function applyKeys(next: Keybindings) {
    saveKeybindings(localStorage, next);
    keys = next;
    editingKeys = false;
  }

  const serverOfTab = (tab: { serverId: string }) =>
    servers.find((server) => server.id === tab.serverId);

  function openTab(server: ServerEntry, database: DatabaseEntry, title?: string, sql = '') {
    const tabTitle = title ?? nextTitle(tabsState, databaseLabel(database));
    const id = crypto.randomUUID();
    tabsState = addTab(tabsState, {
      id,
      title: tabTitle,
      sql,
      serverId: server.id,
      database: database.name,
    });
  }

  $effect(() => {
    const snapshot = serializeTabs($state.snapshot(tabsState));
    if (tabsLoaded) localStorage.setItem(TABS_KEY, snapshot);
  });

  const refresh = async () => (servers = await api.listServers());

  onMount(() => {
    tabsState = deserializeTabs(localStorage.getItem(TABS_KEY));
    tabsLoaded = true;
    refresh().catch((error) => (loadError = t('app.loadError', { error: String(error) })));
  });

  async function save(form: ConnectionForm) {
    await api.saveServer(buildServer(form), form.password || undefined);
    editing = null;
    await refresh();
  }

  async function remove(server: ServerEntry) {
    await api.deleteServer(server.id);
    if (selected?.server.id === server.id) selected = null;
    await refresh();
  }
</script>

<div class="shell">
  <aside>
    <header>
      <strong>MamuteSQL</strong>
      <button
        onclick={() => (editing = { form: emptyForm(crypto.randomUUID()), isSaved: false })}
        aria-label={t('app.newServer')}
      >
        +
      </button>
      <button onclick={() => (historyOpen = true)} aria-label={t('app.history')}>⏱</button>
      <button onclick={() => (editingKeys = true)} aria-label={t('app.keyMapping')}>⌨</button>
      <button onclick={() => (transferringSettings = true)} aria-label={t('app.settings')}>
        ⚙
      </button>
    </header>
    {#if loadError}<p class="error">{loadError}</p>{/if}
    <ServerTree
      {servers}
      selectedKey={selected ? `${selected.server.id}/${selected.database.name}` : null}
      onedit={(server) => (editing = { form: formFromServer(server), isSaved: true })}
      ondelete={remove}
      onselect={(server, database) => {
        selected = { server, database };
        openTab(server, database);
      }}
    />
    {#if selected}
      <ObjectBrowser
        server={selected.server}
        database={selected.database.name}
        onopenscript={(title, sql) =>
          selected && openTab(selected.server, selected.database, title, sql)}
      />
    {/if}
    {#if servers.length === 0 && !loadError}
      <p class="muted hint">{t('app.noServers')}</p>
    {/if}
    <footer>
      <select
        aria-label={t('app.language')}
        value={language.value}
        onchange={(event) => language.set(event.currentTarget.value as Locale)}
      >
        {#each LOCALES as option (option.id)}<option value={option.id}>
            {option.label}
          </option>{/each}
      </select>
    </footer>
  </aside>
  <main>
    {#if tabsState.tabs.length === 0}
      <p class="muted empty">{t('app.pickDatabase')}</p>
    {:else}
      <TabBar
        tabs={tabsState.tabs}
        activeId={tabsState.activeId}
        environmentOf={(tab) => serverOfTab(tab)?.environment}
        onactivate={(id) => (tabsState = activateTab(tabsState, id))}
        onclose={(id) => (tabsState = closeTab(tabsState, id))}
        onmove={(id, index) => (tabsState = moveTab(tabsState, id, index))}
      />
      <div class="panes">
        {#each tabsState.tabs as tab (tab.id)}
          <QueryTab
            {tab}
            environment={serverOfTab(tab)?.environment}
            readOnly={serverOfTab(tab)?.read_only ?? false}
            active={tab.id === tabsState.activeId}
            prefix={PARAM_PREFIX}
            {keys}
            onlogged={logRun}
            onsql={(sql) => (tabsState = setSql(tabsState, tab.id, sql))}
          />
        {/each}
      </div>
    {/if}
  </main>
</div>

{#if historyOpen}
  <HistoryDialog
    {book}
    canOpen={selected !== null}
    onopen={(title, sql) => {
      if (selected) openTab(selected.server, selected.database, title, sql);
      historyOpen = false;
    }}
    onfavorite={(name, sql) =>
      updateBook(addFavorite(book, { id: crypto.randomUUID(), name, sql }))}
    onunfavorite={(id) => updateBook(removeFavorite(book, id))}
    onclose={() => (historyOpen = false)}
  />
{/if}
{#if transferringSettings}
  <SettingsDialog onclose={() => (transferringSettings = false)} onimported={refresh} />
{/if}
{#if editingKeys}
  <KeymapDialog {keys} onsave={applyKeys} oncancel={() => (editingKeys = false)} />
{/if}
{#if editing}
  <ConnectionDialog
    initial={editing.form}
    isSaved={editing.isSaved}
    onsave={save}
    oncancel={() => (editing = null)}
  />
{/if}

<style>
  .shell {
    display: grid;
    grid-template-columns: 280px minmax(0, 1fr);
    /* A fixed row track bounds main to the window; an auto row would grow with a 100k-row grid. */
    grid-template-rows: minmax(0, 1fr);
    height: 100%;
  }
  aside {
    background: var(--bg-raised);
    border-right: 1px solid var(--border-subtle);
    overflow: auto;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: var(--space-3);
  }
  footer {
    padding: var(--space-3);
    border-top: 1px solid var(--border-subtle);
  }
  footer select {
    width: 100%;
  }
  header button {
    padding: 0 var(--space-3);
  }
  main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .panes {
    flex: 1;
    min-height: 0;
  }
  .empty {
    padding: var(--space-5);
  }
  .hint,
  .error {
    padding: 0 var(--space-3);
  }
  .error {
    color: var(--danger);
  }
</style>
