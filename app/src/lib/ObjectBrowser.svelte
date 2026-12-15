<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { onDestroy, untrack } from 'svelte';
  import { api } from './api';
  import DuplicateDialog from './DuplicateDialog.svelte';
  import DependencyDialog from './DependencyDialog.svelte';
  import GrantDialog from './GrantDialog.svelte';
  import InstanceManager from './InstanceManager.svelte';
  import MaintenanceDialog from './MaintenanceDialog.svelte';
  import MetadataSearch from './MetadataSearch.svelte';
  import RoleManager from './RoleManager.svelte';
  import TableEditor from './TableEditor.svelte';
  import {
    loadRecent,
    recentFor,
    saveRecent,
    touchRecent,
    type RecentObject,
  } from './recentObjects';
  import { groupObjects, hasDdl } from './objects';
  import type {
    CatalogObject,
    DuplicateRequest,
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
  }
  let { server, database, onopenscript }: Props = $props();

  let sessionId = $state<string | null>(null);
  let schemas = $state<string[]>([]);
  let loaded = $state<Record<string, CatalogObject[]>>({});
  let open = $state<Record<string, boolean>>({});
  let filter = $state('');
  let duplicating = $state<CatalogObject | null>(null);
  let editing = $state<TableDef | null>(null);
  let recent = $state<RecentObject[]>(loadRecent(localStorage));
  let inspecting = $state<CatalogObject | null>(null);
  let maintaining = $state<CatalogObject | null>(null);
  let granting = $state<CatalogObject | null>(null);
  let managingRoles = $state(false);
  let showingInstance = $state(false);
  let error = $state('');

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

  async function duplicate(request: DuplicateRequest) {
    duplicating = null;
    try {
      const script = await api.duplicateScript(await connect(), request);
      const notes = script.notes.map((note) => `-- NOTE: ${note}\n`).join('');
      onopenscript(t('ob.tabCopy', { name: request.new_name }), notes + script.sql);
    } catch (failure) {
      error = String(failure);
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

  onDestroy(() => {
    if (sessionId) void api.closeSession(sessionId);
  });
</script>

<section class="browser" aria-label={t('ob.aria', { database })}>
  <input
    class="filter"
    placeholder={t('ob.filter')}
    bind:value={filter}
    aria-label={t('ob.filterAria')}
  />
  <MetadataSearch {connect} onopen={showDdl} />
  <button class="roles" onclick={() => (showingInstance = true)} aria-label={t('ob.instanceAria')}>
    {t('ob.instance')}
  </button>
  <button class="roles" onclick={() => (managingRoles = true)} aria-label={t('ob.rolesAria')}>
    {t('ob.roles')}
  </button>
  {#if error}<p class="error">{error}</p>{/if}
  {#if recentFor(recent, server.id, database).length > 0}
    <div class="group">{t('ob.recent')}</div>
    {#each recentFor(recent, server.id, database) as item (`${item.schema}.${item.name}.${item.kind}`)}
      <button class="name" onclick={() => showDdl(item)}>{item.schema}.{item.name}</button>
    {/each}
  {/if}
  <ul>
    {#each schemas as schema (schema)}
      <li>
        <button class="schema" onclick={() => toggle(schema)} aria-expanded={!!open[schema]}>
          {open[schema] ? '▾' : '▸'}
          {schema}
        </button>
        {#if open[schema]}
          {#each groupObjects(loaded[schema] ?? [], filter) as group (group.kind)}
            <div class="group">{group.label} ({group.objects.length})</div>
            {#each group.objects as object (object.kind + object.name)}
              <div class="object">
                <button
                  class="name"
                  disabled={!hasDdl(object.kind)}
                  onclick={() => showDdl(object)}
                  title={hasDdl(object.kind) ? t('ob.ddlTitle') : t('ob.noDdl')}
                >
                  {object.name}
                </button>
                {#if object.kind === 'table' || object.kind === 'view' || object.kind === 'materialized_view'}
                  <button
                    class="dup"
                    onclick={() => (inspecting = object)}
                    aria-label={t('ob.depsAria', { name: object.name })}
                  >
                    {t('ob.deps')}
                  </button>
                {/if}
                {#if object.kind === 'table' || object.kind === 'view' || object.kind === 'sequence'}
                  <button
                    class="dup"
                    onclick={() => (granting = object)}
                    aria-label={t('ob.privilegesAria', { name: object.name })}
                  >
                    {t('ob.privileges')}
                  </button>
                {/if}
                {#if object.kind === 'table' || object.kind === 'materialized_view'}
                  <button
                    class="dup"
                    disabled={server.read_only}
                    title={server.read_only ? t('mt.readOnly') : ''}
                    onclick={() => (maintaining = object)}
                    aria-label={t('ob.maintainAria', { name: object.name })}
                  >
                    {t('ob.maintain')}
                  </button>
                {/if}
                {#if object.kind === 'table'}
                  <button
                    class="dup"
                    onclick={() => startEdit(object)}
                    aria-label={t('ob.editAria', { name: object.name })}
                  >
                    {t('ob.edit')}
                  </button>
                  <button
                    class="dup"
                    onclick={() => (duplicating = object)}
                    aria-label={t('ob.duplicateAria', { name: object.name })}
                  >
                    {t('ob.duplicate')}
                  </button>
                {/if}
              </div>
            {/each}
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
{#if duplicating}
  <DuplicateDialog
    source={duplicating}
    {schemas}
    onsubmit={duplicate}
    oncancel={() => (duplicating = null)}
  />
{/if}

<style>
  .browser {
    border-top: 1px solid var(--border-subtle);
    padding: var(--space-2);
  }
  .filter {
    width: 100%;
    box-sizing: border-box;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .schema,
  .name {
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    padding: var(--space-1) var(--space-2);
  }
  .schema:hover,
  .name:hover:not(:disabled) {
    background: var(--bg-hover);
  }
  .group {
    color: var(--text-muted);
    font-size: 11px;
    padding: var(--space-1) var(--space-4);
  }
  .object {
    display: flex;
    align-items: center;
    padding-left: var(--space-5);
  }
  .object:hover .dup,
  .object:focus-within .dup {
    visibility: visible;
  }
  .dup {
    visibility: hidden;
    font-size: 11px;
    padding: 0 var(--space-2);
    white-space: nowrap;
  }
  .name:disabled {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
    margin: var(--space-2) 0;
  }
</style>
