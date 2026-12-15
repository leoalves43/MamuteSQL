<script lang="ts">
  import { api } from './api';
  import { buildProbe, mergeDiscovered, validateForm, type ConnectionForm } from './connectionForm';

  interface Props {
    initial: ConnectionForm;
    isSaved: boolean;
    onsave: (form: ConnectionForm) => Promise<void>;
    oncancel: () => void;
  }
  let { initial, isSaved, onsave, oncancel }: Props = $props();

  // The dialog edits a private copy; `initial` is only read once, on open.
  // svelte-ignore state_referenced_locally
  let form = $state<ConnectionForm>($state.snapshot(initial));
  let busy = $state(false);
  let status = $state('');
  let problems = $state<string[]>([]);

  async function loadDatabases() {
    busy = true;
    problems = [];
    try {
      const result = await api.probeServer(buildProbe(form, isSaved));
      form.databases = mergeDiscovered(form.databases, result.databases);
      status = `Connected: PostgreSQL ${result.version}, ${result.databases.length} databases`;
    } catch (error) {
      status = '';
      problems = [String(error)];
    } finally {
      busy = false;
    }
  }

  async function submit() {
    problems = validateForm(form);
    if (problems.length > 0) return;
    busy = true;
    try {
      await onsave(form);
    } catch (error) {
      problems = [String(error)];
    } finally {
      busy = false;
    }
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label="Connection">
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      void submit();
    }}
  >
    <h2>{isSaved ? 'Edit server' : 'New server'}</h2>

    <label>
      Alias <input bind:value={form.alias} placeholder="Name shown in the tree, e.g. Producao" />
    </label>
    <div class="row">
      <label class="grow">Host <input bind:value={form.host} placeholder="10.0.0.5" /></label>
      <label class="port">Port <input bind:value={form.port} inputmode="numeric" /></label>
    </div>
    <div class="row">
      <label class="grow">User <input bind:value={form.user} autocomplete="off" /></label>
      <label class="grow">
        Password
        <input
          type="password"
          bind:value={form.password}
          autocomplete="new-password"
          placeholder={isSaved ? 'blank keeps the saved password' : ''}
        />
      </label>
    </div>
    <div class="row">
      <label class="grow">
        SSL
        <select bind:value={form.sslMode}>
          <option value="prefer">Prefer</option>
          <option value="require">Require</option>
          <option value="disable">Disable</option>
        </select>
      </label>
      <label class="grow">
        Environment
        <select bind:value={form.environment}>
          <option value="dev">Development</option>
          <option value="staging">Staging</option>
          <option value="prod">Production</option>
        </select>
      </label>
    </div>
    <label class="check">
      <input type="checkbox" bind:checked={form.readOnly} /> Read-only connection
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={form.useSsh} /> Connect through an SSH tunnel
    </label>
    {#if form.useSsh}
      <div class="row">
        <label class="grow">SSH host <input bind:value={form.sshHost} /></label>
        <label>SSH port <input bind:value={form.sshPort} inputmode="numeric" /></label>
      </div>
      <div class="row">
        <label class="grow">SSH user <input bind:value={form.sshUser} /></label>
        <label class="grow">
          Key file
          <input bind:value={form.sshKeyPath} placeholder="blank: ssh-agent / ~/.ssh/config" />
        </label>
      </div>
    {/if}

    <div class="row">
      <button type="button" onclick={loadDatabases} disabled={busy}>Load databases</button>
      <span class="muted">{status}</span>
    </div>
    <ul class="dbs">
      {#each form.databases as db (db.name)}
        <li>
          <label class="check">
            <input type="checkbox" bind:checked={db.selected} />
            {db.name}
          </label>
          <input class="alias" bind:value={db.alias} placeholder="alias" disabled={!db.selected} />
        </li>
      {/each}
    </ul>

    {#each problems as problem}<p class="error">{problem}</p>{/each}
    <div class="row end">
      <button type="button" onclick={oncancel}>Cancel</button>
      <button class="primary" type="submit" disabled={busy}>Save</button>
    </div>
  </form>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.7);
    display: grid;
    place-items: center;
  }
  .dialog {
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: 560px;
    max-height: 90vh;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-muted);
  }
  .check {
    flex-direction: row;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-primary);
  }
  .check input {
    width: auto;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    align-items: end;
  }
  .row.end {
    justify-content: flex-end;
  }
  .grow {
    flex: 1;
  }
  .port {
    width: 90px;
  }
  .dbs {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .dbs li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .dbs li > :first-child {
    flex: 1;
  }
  .alias {
    width: 180px;
  }
  .error {
    margin: 0;
    color: var(--danger);
  }
</style>
