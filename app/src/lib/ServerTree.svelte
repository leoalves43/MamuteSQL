<script lang="ts">
  import { t } from './i18n/index.svelte';
  import ContextRow from './ContextRow.svelte';
  import { transferEntries } from './transferMenu';
  import { databaseLabel, serverLabel } from './connectionForm';
  import type { DatabaseEntry, ServerEntry } from './types';

  interface Props {
    servers: ServerEntry[];
    selectedKey: string | null;
    onedit: (server: ServerEntry) => void;
    ondelete: (server: ServerEntry) => void;
    onselect: (server: ServerEntry, database: DatabaseEntry) => void;
  }
  let { servers, selectedKey, onedit, ondelete, onselect }: Props = $props();

  let collapsed = $state<Record<string, boolean>>({});
  let confirmingDelete = $state<string | null>(null);

  const keyOf = (server: ServerEntry, db: DatabaseEntry) => `${server.id}/${db.name}`;

  // Two clicks instead of a native confirm(): browser dialogs are avoided in this app.
  function askThenDelete(server: ServerEntry) {
    if (confirmingDelete !== server.id) {
      confirmingDelete = server.id;
      return;
    }
    confirmingDelete = null;
    ondelete(server);
  }
</script>

<ul class="servers">
  {#each servers as server (server.id)}
    <li>
      <div class="server-row">
        <button
          class="toggle"
          onclick={() => (collapsed[server.id] = !collapsed[server.id])}
          aria-label={t('tree.toggle', { name: serverLabel(server) })}
          aria-expanded={!collapsed[server.id]}
        >
          {collapsed[server.id] ? '▸' : '▾'}
        </button>
        <span class="dot {server.environment}" title={server.environment}></span>
        <span class="label" title="{server.host}:{server.port}">{serverLabel(server)}</span>
        <span class="actions">
          <button
            onclick={() => onedit(server)}
            aria-label={t('tree.editAria', { name: serverLabel(server) })}
          >
            {t('tree.edit')}
          </button>
          <button
            class="danger"
            onclick={() => askThenDelete(server)}
            aria-label={t('tree.deleteAria', { name: serverLabel(server) })}
          >
            {confirmingDelete === server.id ? t('tree.sure') : t('tree.delete')}
          </button>
        </span>
      </div>
      {#if !collapsed[server.id]}
        <ul class="databases">
          {#each server.databases as db (db.name)}
            <li>
              <ContextRow
                entries={transferEntries(server, db.name)}
                ariaLabel={t('bk.databaseActions', { database: databaseLabel(db) })}
              >
                <button
                  class="db"
                  class:selected={selectedKey === keyOf(server, db)}
                  onclick={() => onselect(server, db)}
                  title={db.name}
                >
                  {databaseLabel(db)}
                </button>
              </ContextRow>
            </li>
          {/each}
        </ul>
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .server-row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
  }
  .server-row:hover {
    background: var(--bg-hover);
  }
  .server-row:hover .actions,
  .server-row:focus-within .actions {
    visibility: visible;
  }
  .actions {
    visibility: hidden;
    margin-left: auto;
    display: flex;
    gap: var(--space-1);
  }
  .actions button {
    padding: 0 var(--space-2);
    font-size: 11px;
  }
  .toggle {
    border: 0;
    background: none;
    padding: 0 var(--space-1);
    color: var(--text-muted);
  }
  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex: none;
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
  .databases {
    padding-left: var(--space-5);
  }
  .db {
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    padding: var(--space-1) var(--space-2);
  }
  .db:hover {
    background: var(--bg-hover);
  }
  .db.selected {
    background: var(--bg-hover);
    color: var(--accent-primary);
  }
</style>
