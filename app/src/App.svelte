<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './lib/api';
  import ConnectionDialog from './lib/ConnectionDialog.svelte';
  import {
    buildServer,
    databaseLabel,
    emptyForm,
    formFromServer,
    serverLabel,
    type ConnectionForm,
  } from './lib/connectionForm';
  import ServerTree from './lib/ServerTree.svelte';
  import type { DatabaseEntry, ServerEntry } from './lib/types';

  interface Editing {
    form: ConnectionForm;
    isSaved: boolean;
  }

  let servers = $state<ServerEntry[]>([]);
  let editing = $state<Editing | null>(null);
  let selected = $state<{ server: ServerEntry; database: DatabaseEntry } | null>(null);
  let loadError = $state('');

  const refresh = async () => (servers = await api.listServers());

  onMount(() => {
    refresh().catch((error) => (loadError = `Cannot read saved servers: ${error}`));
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
      <strong>Mamute</strong>
      <button
        onclick={() => (editing = { form: emptyForm(crypto.randomUUID()), isSaved: false })}
        aria-label="New server"
      >
        +
      </button>
    </header>
    {#if loadError}<p class="error">{loadError}</p>{/if}
    <ServerTree
      {servers}
      selectedKey={selected ? `${selected.server.id}/${selected.database.name}` : null}
      onedit={(server) => (editing = { form: formFromServer(server), isSaved: true })}
      ondelete={remove}
      onselect={(server, database) => (selected = { server, database })}
    />
    {#if servers.length === 0 && !loadError}
      <p class="muted hint">No servers yet. Press + to register one.</p>
    {/if}
  </aside>
  <main>
    {#if selected}
      <p class="muted">
        {serverLabel(selected.server)} / {databaseLabel(selected.database)} — the SQL editor arrives in
        the next task.
      </p>
    {:else}
      <p class="muted">Select a database in the tree.</p>
    {/if}
  </main>
</div>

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
    grid-template-columns: 280px 1fr;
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
  header button {
    padding: 0 var(--space-3);
  }
  main {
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
