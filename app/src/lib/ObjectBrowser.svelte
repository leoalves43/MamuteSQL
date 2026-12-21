<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { onDestroy, untrack } from 'svelte';
  import { api } from './api';
  import ObjectChangeDialog from './ObjectChangeDialog.svelte';
  import { ObjectChangeForm, type ChangeAction } from './objectChange.svelte';
  import DependencyDialog from './DependencyDialog.svelte';
  import GrantDialog from './GrantDialog.svelte';
  import ImportDialog from './ImportDialog.svelte';
  import InstanceManager from './InstanceManager.svelte';
  import MaintenanceDialog from './MaintenanceDialog.svelte';
  import DropdownMenu from './DropdownMenu.svelte';
  import MetadataSearch from './MetadataSearch.svelte';
  import ObjectRow from './ObjectRow.svelte';
  import ContextRow from './ContextRow.svelte';
  import { typedFilter } from './typeToFilter';
  import { transferEntries } from './transferMenu';
  import { askBackup } from './transferRequest.svelte';
  import type { MenuEntry } from './menu';
  import type { ObjectActionId } from './objectActions';
  import RoleManager from './RoleManager.svelte';
  import TableEditor from './TableEditor.svelte';
  import {
    forgetRecent,
    loadRecent,
    recentFor,
    saveRecent,
    touchRecent,
    type RecentObject,
  } from './recentObjects';
  import { groupObjects, hasDdl, isFolderOpen } from './objects';
  import type {
    CatalogObject,
    ObjectRequest,
    Script,
    MaintenanceAction,
    ServerEntry,
    TableDef,
    TableEdit,
  } from './types';

  interface Props {
    server: ServerEntry;
    database: string;
    /** Opens `sql` in a new query tab of this database. */
    onopenscript: (title: string, sql: string) => void;
    onopentable: (schema: string, name: string) => void;
  }
  let { server, database, onopenscript, onopentable }: Props = $props();

  let sessionId = $state<string | null>(null);
  let schemas = $state<string[]>([]);
  let loaded = $state<Record<string, CatalogObject[]>>({});
  let open = $state<Record<string, boolean>>({});
  /** Category folders the user expanded, by `schema/kind`. */
  let folders = $state<Record<string, boolean>>({});
  let filter = $state('');
  let search: HTMLInputElement | undefined = $state();
  let changing = $state<ObjectChangeForm | null>(null);
  let editing = $state<TableDef | null>(null);
  let recent = $state<RecentObject[]>(loadRecent(localStorage));
  let inspecting = $state<CatalogObject | null>(null);
  let maintaining = $state<CatalogObject | null>(null);
  let granting = $state<CatalogObject | null>(null);
  let importing = $state<{ object: CatalogObject; path: string } | null>(null);
  let managingRoles = $state(false);
  let showingInstance = $state(false);
  let error = $state('');
  let revision = $state(0);

  function remember(object: CatalogObject) {
    recent = touchRecent(recent, { ...object, serverId: server.id, database });
    saveRecent(localStorage, recent);
  }

  async function connect(): Promise<string> {
    if (sessionId) return sessionId;
    const id = await api.openSession(server.id, database);
    sessionId = id;
    return id;
  }

  async function reload() {
    error = '';
    try {
      schemas = await api.listSchemas(await connect());
      loaded = {};
    } catch (failure) {
      error = String(failure);
    }
  }

  async function toggle(schema: string) {
    open[schema] = !open[schema];
    if (!open[schema] || loaded[schema]) return;
    try {
      loaded[schema] = await api.listObjects(await connect(), schema);
    } catch (failure) {
      error = String(failure);
    }
  }

  async function showDdl(object: CatalogObject) {
    remember(object);
    try {
      const script = await api.objectDdl(await connect(), object.schema, object.name, object.kind);
      onopenscript(t('ob.tabDdl', { name: object.name }), script.sql);
    } catch (failure) {
      error = String(failure);
    }
  }

  function startChange(object: CatalogObject, action: ChangeAction) {
    const backend = {
      signatures: async (of: CatalogObject) =>
        api.objectSignatures(await connect(), of.schema, of.name, of.kind),
      script: async (request: ObjectRequest) => api.objectChangeScript(await connect(), request),
      dependents: (request: ObjectRequest) => api.dropDependents(server.id, database, request),
      apply: (request: ObjectRequest) => api.applyObjectChange(server.id, database, request),
    };
    changing = new ObjectChangeForm(backend, object, action, server.environment === 'prod');
  }

  function openChangeScript(script: Script) {
    const name = changing?.object.name ?? '';
    changing = null;
    const notes = script.notes.map((note) => `-- NOTE: ${note}\n`).join('');
    onopenscript(t('ob.tabChange', { name }), notes + script.sql);
  }

  /** Reloads the schemas the change touched and drops the old name from the recent list. */
  async function finishChange() {
    const form = changing;
    changing = null;
    if (!form) return;
    revision++;
    if (form.action !== 'duplicate') {
      recent = forgetRecent(recent, { ...form.object, serverId: server.id, database });
      saveRecent(localStorage, recent);
    }
    for (const schema of new Set([form.object.schema, form.targetSchema])) {
      if (!loaded[schema]) continue;
      try {
        loaded[schema] = await api.listObjects(await connect(), schema);
      } catch (failure) {
        error = String(failure);
      }
    }
  }

  async function runMaintenance(action: MaintenanceAction) {
    const object = maintaining;
    maintaining = null;
    if (!object) return;
    try {
      const script = await api.maintenanceScript(action, object.schema, object.name, object.kind);
      onopenscript(t('ob.tabMaintain', { name: object.name }), script.sql);
    } catch (failure) {
      error = String(failure);
    }
  }

  async function startEdit(object: CatalogObject) {
    remember(object);
    try {
      editing = await api.tableDefinition(await connect(), object.schema, object.name);
    } catch (failure) {
      error = String(failure);
    }
  }

  async function submitEdit(edit: TableEdit) {
    const table = editing;
    editing = null;
    if (!table) return;
    try {
      const script = await api.alterTableScript(await connect(), table.schema, table.name, edit);
      const notes = script.notes.map((note) => `-- NOTE: ${note}\n`).join('');
      onopenscript(t('ob.tabAlter', { name: table.name }), notes + script.sql);
    } catch (failure) {
      error = String(failure);
    }
  }

  $effect(() => {
    // Only server/database may trigger this; reading sessionId here would loop (we write it).
    void server.id;
    void database;
    untrack(() => {
      const previous = sessionId;
      sessionId = null;
      if (previous) void api.closeSession(previous);
      void reload();
    });
  });

  async function startImport(object: CatalogObject) {
    remember(object);
    try {
      const path = await api.pickImportPath();
      if (path) importing = { object, path };
    } catch (failure) {
      error = String(failure);
    }
  }

  function openTable(object: CatalogObject) {
    remember(object);
    onopentable(object.schema, object.name);
  }

  function onObjectAction(id: ObjectActionId, object: CatalogObject) {
    const actions: Record<ObjectActionId, () => void> = {
      ddl: () => void showDdl(object),
      import: () => void startImport(object),
      edit: () => void startEdit(object),
      duplicate: () => startChange(object, 'duplicate'),
      rename: () => startChange(object, 'rename'),
      drop: () => startChange(object, 'drop'),
      dependencies: () => (inspecting = object),
      privileges: () => (granting = object),
      maintenance: () => (maintaining = object),
    };
    actions[id]();
  }

  const toolEntries = $derived<MenuEntry[]>([
    {
      kind: 'item',
      id: 'instance',
      label: t('ob.instance'),
      onselect: () => (showingInstance = true),
    },
    { kind: 'item', id: 'roles', label: t('ob.roles'), onselect: () => (managingRoles = true) },
    ...transferEntries(server, database),
  ]);

  const schemaEntries = (schema: string): MenuEntry[] => [
    {
      kind: 'item',
      id: 'backup-schema',
      label: t('bk.backupSchema'),
      onselect: () => askBackup(server, database, schema),
    },
  ];

  // Only from an object, schema or folder button: fields and open menus keep their keys.
  function onListKey(event: KeyboardEvent) {
    const target = event.target;
    if (!(target instanceof HTMLButtonElement) || target.closest('[role="menu"]')) return;
    const next = typedFilter(filter, event);
    if (next === null) return;
    event.preventDefault();
    filter = next;
    // The focused item may be filtered away; the search box stays.
    search?.focus();
  }

  onDestroy(() => {
    if (sessionId) void api.closeSession(sessionId);
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="browser" aria-label={t('ob.aria', { database })} onkeydown={onListKey}>
  <div class="head">
    <input
      class="filter"
      type="search"
      placeholder={t('ob.filter')}
      bind:value={filter}
      bind:this={search}
      onkeydown={(event) => event.key === 'Escape' && (filter = '')}
      aria-label={t('ob.filterAria')}
    />
    <DropdownMenu entries={toolEntries} ariaLabel={t('ob.tools.aria')} align="end">
      {t('ob.tools')} ▾
    </DropdownMenu>
  </div>
  <MetadataSearch
    {connect}
    query={filter}
    onopen={showDdl}
    readOnly={server.read_only}
    onaction={onObjectAction}
    {revision}
  />
  {#if error}<p class="error">{error}</p>{/if}
  {#if recentFor(recent, server.id, database).length > 0}
    <div class="group">{t('ob.recent')}</div>
    {#each recentFor(recent, server.id, database) as item (`${item.schema}.${item.name}.${item.kind}`)}
      <ObjectRow
        object={item}
        label={`${item.schema}.${item.name}`}
        readOnly={server.read_only}
        onaction={onObjectAction}
        onopen={openTable}
      />
    {/each}
  {/if}
  <ul>
    {#each schemas as schema (schema)}
      <li>
        <ContextRow entries={schemaEntries(schema)} ariaLabel={t('bk.schemaActions', { schema })}>
          <button class="schema" onclick={() => toggle(schema)} aria-expanded={!!open[schema]}>
            {open[schema] ? '▾' : '▸'}
            {schema}
          </button>
        </ContextRow>
        {#if open[schema]}
          {#each groupObjects(loaded[schema] ?? [], filter) as group (group.kind)}
            {@const expanded = isFolderOpen(folders, schema, group.kind, filter)}
            <button
              class="folder"
              aria-expanded={expanded}
              onclick={() => (folders[`${schema}/${group.kind}`] = !expanded)}
            >
              {expanded ? '▾' : '▸'}
              {group.label} ({group.objects.length})
            </button>
            {#if expanded}
              {#each group.objects as object (object.kind + object.name)}
                <ObjectRow
                  {object}
                  readOnly={server.read_only}
                  onaction={onObjectAction}
                  onopen={openTable}
                />
              {/each}
            {/if}
          {/each}
        {/if}
      </li>
    {/each}
  </ul>
</section>

{#if showingInstance}
  <InstanceManager
    {connect}
    readOnly={server.read_only}
    onscript={onopenscript}
    onclose={() => (showingInstance = false)}
  />
{/if}
{#if managingRoles}
  <RoleManager {connect} onscript={onopenscript} onclose={() => (managingRoles = false)} />
{/if}
{#if granting}
  <GrantDialog
    object={granting}
    {connect}
    onscript={onopenscript}
    onclose={() => (granting = null)}
  />
{/if}
{#if importing}
  <ImportDialog
    target={{
      server_id: server.id,
      database,
      schema: importing.object.schema,
      table: importing.object.name,
    }}
    path={importing.path}
    environment={server.environment}
    onclose={() => (importing = null)}
  />
{/if}
{#if maintaining}
  <MaintenanceDialog
    object={maintaining}
    onsubmit={runMaintenance}
    oncancel={() => (maintaining = null)}
  />
{/if}
{#if inspecting}
  <DependencyDialog object={inspecting} {connect} onclose={() => (inspecting = null)} />
{/if}
{#if editing}
  <TableEditor table={editing} onsubmit={submitEdit} oncancel={() => (editing = null)} />
{/if}
{#if changing}
  <ObjectChangeDialog
    form={changing}
    {schemas}
    onscript={openChangeScript}
    ondone={() => void finishChange()}
    oncancel={() => (changing = null)}
  />
{/if}

<style>
  .browser {
    border-top: 1px solid var(--border-subtle);
    padding: var(--space-2);
  }
  .head {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .filter {
    flex: 1;
    min-width: 0;
    box-sizing: border-box;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .schema {
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    padding: var(--space-1) var(--space-2);
  }
  .schema:hover {
    background: var(--bg-hover);
  }
  .folder {
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    color: var(--text-muted);
    font-size: var(--size-small);
    padding: var(--space-1) var(--space-4);
  }
  .folder:hover {
    background: var(--bg-hover);
    color: var(--cor-texto);
  }
  .group {
    color: var(--text-muted);
    font-size: var(--size-small);
    padding: var(--space-1) var(--space-4);
  }
  .error {
    color: var(--danger);
    margin: var(--space-2) 0;
  }
</style>
