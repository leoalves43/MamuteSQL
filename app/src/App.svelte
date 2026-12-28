<script lang="ts">
  import { t } from './lib/i18n/index.svelte';
  import MenuBar from './lib/MenuBar.svelte';
  import AboutDialog from './lib/AboutDialog.svelte';
  import Splash from './lib/Splash.svelte';
  import { onMount, untrack } from 'svelte';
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
    storeOverLog,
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
  import TransferHost from './lib/TransferHost.svelte';
  import SidebarResizer from './lib/SidebarResizer.svelte';
  import { loadWidth } from './lib/sidebarWidth';
  import TabBar from './lib/TabBar.svelte';
  import { asksNewQuery } from './lib/newTabShortcut';
  import type { QueryTab as QueryTabState } from './lib/tabs';
  import TableTab from './lib/TableTab.svelte';
  import ConfirmDialog from './lib/ConfirmDialog.svelte';
  import UpdateDialog from './lib/UpdateDialog.svelte';
  import { ABOUT_INFO } from './lib/aboutInfo';
  import { AppUpdate } from './lib/appUpdate.svelte';
  import { UnsavedChanges } from './lib/unsavedChanges.svelte';
  import {
    activateTab,
    findTabFor,
    findTableTab,
    addTab,
    closeTab,
    deserializeTabs,
    moveTab,
    nextTitle,
    queryTabIds,
    renameTab,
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
  const unsaved = new UnsavedChanges();
  const update = new AppUpdate(api.update, {
    storage: localStorage,
    now: Date.now,
    currentVersion: ABOUT_INFO.version,
    mayClose: () => unsaved.confirm(),
  });
  let updateOpen = $state(false);

  function showUpdate(ask: boolean) {
    updateOpen = true;
    if (ask) void update.checkNow();
  }

  const TABS_KEY = 'mamutesql.tabs';
  // Fixed for now; becomes a preference (default ':') in a later task.
  const PARAM_PREFIX = ':';
  let keys = $state<Keybindings>(loadKeybindings(localStorage));
  let editingKeys = $state(false);
  let transferringSettings = $state(false);
  let aboutOpen = $state(false);
  let splashVisible = $state(true);
  let book = $state<QueryBook>(loadBook(localStorage));
  let historyOpen = $state(false);

  let favoritesUnsaved = $state(false);
  let tabsUnsaved = $state(false);
  // Frees the space a history saved by an older version may still take.
  saveBook(
    localStorage,
    untrack(() => book),
  );

  function updateBook(next: QueryBook) {
    book = next;
    favoritesUnsaved = !saveBook(localStorage, next);
  }

  const logRun = (entry: LogEntry) => updateBook(appendLog(book, entry));

  function applyKeys(next: Keybindings) {
    saveKeybindings(localStorage, next);
    keys = next;
    editingKeys = false;
  }

  const serverOfTab = (tab: { serverId: string }) =>
    servers.find((server) => server.id === tab.serverId);

  /** The monitor names a connection `user@host:port/database`: opens the SQL on that one, else on the selected. */
  function openSqlOn(connection: string, sql: string) {
    const title = t('mon.tab');
    for (const server of servers) {
      const prefix = `${server.user}@${server.host}:${server.port}/`;
      const database = server.databases.find((entry) => connection === prefix + entry.name);
      if (database) return openTab(server, database, title, sql);
    }
    if (selected) openTab(selected.server, selected.database, title, sql);
  }

  function databaseOf(tab: QueryTabState) {
    const server = serverOfTab(tab);
    const database = server?.databases.find((entry) => entry.name === tab.database);
    return server && database ? { server, database } : null;
  }

  function originOf(tab: QueryTabState) {
    const server = serverOfTab(tab);
    return server ? `${serverLabel(server)} / ${tab.database}` : tab.database;
  }

  function newQuery(from = tabsState.tabs.find((tab) => tab.id === tabsState.activeId)) {
    const target = (from && databaseOf(from)) ?? selected;
    if (target) openTab(target.server, target.database);
  }

  function onShortcut(event: KeyboardEvent) {
    if (!asksNewQuery(event) || document.querySelector('[aria-modal="true"]')) return;
    event.preventDefault();
    newQuery();
  }

  let closingAll = $state<string[] | null>(null);

  async function closeMany(ids: string[]) {
    closingAll = null;
    if (await unsaved.confirm(ids)) tabsState = ids.reduce(closeTab, tabsState);
  }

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

  /** With a `condition` the table always opens in a window of its own, already filtered. */
  function openTable(
    server: ServerEntry,
    database: DatabaseEntry,
    schema: string,
    name: string,
    condition?: string,
  ) {
    const open = findTableTab(tabsState, server.id, database.name, schema, name);
    if (open && !condition) return void (tabsState = activateTab(tabsState, open.id));
    tabsState = addTab(tabsState, {
      id: crypto.randomUUID(),
      title: `${schema}.${name}`,
      sql: '',
      serverId: server.id,
      database: database.name,
      table: { schema, name, condition },
    });
  }

  $effect(() => {
    const snapshot = serializeTabs($state.snapshot(tabsState));
    if (!tabsLoaded) return;
    tabsUnsaved = !storeOverLog(
      localStorage,
      TABS_KEY,
      snapshot,
      untrack(() => book),
    );
  });

  const newServer = () => (editing = { form: emptyForm(crypto.randomUUID()), isSaved: false });

  const refresh = async () => (servers = await api.listServers());

  async function close(id: string) {
    if (await unsaved.confirm([id])) tabsState = closeTab(tabsState, id);
  }

  onMount(() => {
    void api.onCloseRequested(() => unsaved.confirm());
    void update.checkOnStart();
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

  let sidebarWidth = $state(loadWidth(localStorage, window.innerWidth));
</script>

<svelte:window onkeydown={onShortcut} />

<div class="window">
  <MenuBar
    onnewserver={newServer}
    ontransfer={() => (transferringSettings = true)}
    onkeys={() => (editingKeys = true)}
    onhistory={() => (historyOpen = true)}
    onabout={() => (aboutOpen = true)}
    {update}
    onupdate={showUpdate}
  />
  <div class="shell" style:grid-template-columns="{sidebarWidth}px minmax(0, 1fr)">
    <div class="side">
      <aside>
        <header>
          <strong class="brand">MamuteSQL</strong>
          <span class="actions">
            <button
              class="ghost"
              onclick={newServer}
              aria-label={t('app.newServer')}
              title={t('app.newServer')}
            >
              +
            </button>
          </span>
        </header>
        {#if loadError}<p class="error">{loadError}</p>{/if}
        {#if tabsUnsaved}<p class="error" role="alert">{t('app.tabsUnsaved')}</p>{/if}
        {#if favoritesUnsaved}<p class="error" role="alert">{t('app.favoritesUnsaved')}</p>{/if}
        <ServerTree
          {servers}
          selectedKey={selected ? `${selected.server.id}/${selected.database.name}` : null}
          onedit={(server) => (editing = { form: formFromServer(server), isSaved: true })}
          ondelete={remove}
          onselect={(server, database) => {
            selected = { server, database };
            const existing = findTabFor(tabsState, server.id, database.name);
            if (existing) tabsState = activateTab(tabsState, existing.id);
            else openTab(server, database);
          }}
        />
        {#if selected}
          <ObjectBrowser
            server={selected.server}
            database={selected.database.name}
            onopenscript={(title, sql) =>
              selected && openTab(selected.server, selected.database, title, sql)}
            onopentable={(schema, name) =>
              selected && openTable(selected.server, selected.database, schema, name)}
            onopensqlon={openSqlOn}
          />
        {/if}
        {#if servers.length === 0 && !loadError}
          <p class="muted hint">{t('app.noServers')}</p>
        {/if}
      </aside>
      <SidebarResizer bind:width={sidebarWidth} />
    </div>
    <main>
      {#if tabsState.tabs.length === 0}
        <p class="muted empty">{t('app.pickDatabase')}</p>
      {:else}
        <TabBar
          tabs={tabsState.tabs}
          activeId={tabsState.activeId}
          environmentOf={(tab) => serverOfTab(tab)?.environment}
          onactivate={(id) => (tabsState = activateTab(tabsState, id))}
          onclose={close}
          onmove={(id, index) => (tabsState = moveTab(tabsState, id, index))}
          {originOf}
          onnew={newQuery}
          onrename={(id, title) => (tabsState = renameTab(tabsState, id, title))}
          oncloseall={(of) => (closingAll = queryTabIds(tabsState, of))}
        />
        <div class="panes">
          {#each tabsState.tabs as tab (tab.id)}
            {#if tab.table}
              <TableTab
                {tab}
                table={tab.table}
                environment={serverOfTab(tab)?.environment}
                readOnly={serverOfTab(tab)?.read_only ?? false}
                active={tab.id === tabsState.activeId}
                {unsaved}
                onopentable={(schema, name, condition) => {
                  const target = databaseOf(tab);
                  if (target) openTable(target.server, target.database, schema, name, condition);
                }}
              />
            {:else}
              <QueryTab
                {tab}
                environment={serverOfTab(tab)?.environment}
                readOnly={serverOfTab(tab)?.read_only ?? false}
                active={tab.id === tabsState.activeId}
                prefix={PARAM_PREFIX}
                {keys}
                {unsaved}
                onlogged={logRun}
                onsql={(sql) => (tabsState = setSql(tabsState, tab.id, sql))}
              />
            {/if}
          {/each}
        </div>
      {/if}
    </main>
  </div>
</div>

{#if updateOpen}
  <UpdateDialog {update} onclose={() => (updateOpen = false)} />
{/if}
{#if unsaved.question}
  <ConfirmDialog
    title={t('unsaved.title')}
    lines={[t('unsaved.line', { count: unsaved.question.count })]}
    confirmLabel={t('unsaved.discard')}
    onconfirm={() => unsaved.question?.answer(true)}
    oncancel={() => unsaved.question?.answer(false)}
  />
{/if}
{#if closingAll}
  <ConfirmDialog
    title={t('tab.closeAll')}
    lines={[t('tab.closeAllLine', { count: closingAll.length })]}
    confirmLabel={t('common.close')}
    onconfirm={() => void closeMany(closingAll ?? [])}
    oncancel={() => (closingAll = null)}
  />
{/if}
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
<TransferHost onchanged={() => void refresh()} />
{#if aboutOpen}
  <AboutDialog onclose={() => (aboutOpen = false)} />
{/if}
{#if splashVisible}
  <Splash ondone={() => (splashVisible = false)} />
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
  .window {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    height: 100%;
  }
  .shell {
    min-height: 0;
    display: grid;
    /* A fixed row track bounds main to the window; an auto row would grow with a 100k-row grid. */
    grid-template-rows: minmax(0, 1fr);
  }
  /* Holds the resize handle still while the sidebar scrolls. */
  .side {
    position: relative;
    display: flex;
    min-height: 0;
  }
  aside {
    flex: 1;
    min-width: 0;
    background: var(--bg-raised);
    border-right: 1px solid var(--border-subtle);
    overflow: auto;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: var(--space-3);
    border-bottom: 2px solid transparent;
    border-image: var(--gradiente-marca) 1;
  }
  .brand {
    font-size: var(--size-base);
    background: var(--gradiente-marca);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }
  .actions {
    display: flex;
    gap: var(--space-1);
  }
  .ghost {
    border-color: transparent;
    background: none;
    padding: var(--space-1) var(--space-3);
    color: var(--cor-texto-secundario);
  }
  .ghost:hover {
    background: var(--bg-hover);
    color: var(--cor-texto);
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
