<script lang="ts">
  import { t } from './i18n/index.svelte';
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
  // Data, not text: the sentence is built at render time so it follows a language switch.
  let connected = $state<{ version: string; count: number } | null>(null);
  let problems = $state<string[]>([]);

  async function loadDatabases() {
    busy = true;
    problems = [];
    try {
      const result = await api.probeServer(buildProbe(form, isSaved));
      form.databases = mergeDiscovered(form.databases, result.databases);
      connected = { version: result.version, count: result.databases.length };
    } catch (error) {
      connected = null;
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

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('conn.aria')}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      void submit();
    }}
  >
    <h2>{isSaved ? t('conn.titleEdit') : t('conn.titleNew')}</h2>

    <label>
      {t('conn.alias')} <input bind:value={form.alias} placeholder={t('conn.aliasHint')} />
    </label>
    <div class="row">
      <label class="grow">
        {t('conn.host')} <input bind:value={form.host} placeholder="10.0.0.5" />
      </label>
      <label class="port">
        {t('conn.port')} <input bind:value={form.port} inputmode="numeric" />
      </label>
    </div>
    <div class="row">
      <label class="grow">
        {t('conn.user')} <input bind:value={form.user} autocomplete="off" />
      </label>
      <label class="grow">
        {t('conn.password')}
        <input
          type="password"
          bind:value={form.password}
          autocomplete="new-password"
          placeholder={isSaved ? t('conn.passwordKeep') : ''}
        />
      </label>
    </div>
    <div class="row">
      <label class="grow">
        {t('conn.ssl')}
        <select bind:value={form.sslMode}>
          <option value="prefer">{t('conn.ssl.prefer')}</option>
          <option value="require">{t('conn.ssl.require')}</option>
          <option value="disable">{t('conn.ssl.disable')}</option>
        </select>
      </label>
      <label class="grow">
        {t('conn.environment')}
        <select bind:value={form.environment}>
          <option value="dev">{t('conn.env.dev')}</option>
          <option value="staging">{t('conn.env.staging')}</option>
          <option value="prod">{t('conn.env.prod')}</option>
        </select>
      </label>
    </div>
    <label class="check">
      <input type="checkbox" bind:checked={form.readOnly} />
      {t('conn.readOnly')}
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={form.useSsh} />
      {t('conn.useSsh')}
    </label>
    {#if form.useSsh}
      <div class="row">
        <label class="grow">{t('conn.sshHost')} <input bind:value={form.sshHost} /></label>
        <label>{t('conn.sshPort')} <input bind:value={form.sshPort} inputmode="numeric" /></label>
      </div>
      <div class="row">
        <label class="grow">{t('conn.sshUser')} <input bind:value={form.sshUser} /></label>
        <label class="grow">
          {t('conn.sshKey')}
          <input bind:value={form.sshKeyPath} placeholder={t('conn.sshKeyHint')} />
        </label>
      </div>
    {/if}

    <div class="row">
      <button type="button" onclick={loadDatabases} disabled={busy}>
        {t('conn.loadDatabases')}
      </button>
      <span class="muted">{connected ? t('conn.connected', connected) : ''}</span>
    </div>
    <ul class="dbs">
      {#each form.databases as db (db.name)}
        <li>
          <label class="check">
            <input type="checkbox" bind:checked={db.selected} />
            {db.name}
          </label>
          <input
            class="alias"
            bind:value={db.alias}
            placeholder={t('conn.dbAlias')}
            disabled={!db.selected}
          />
        </li>
      {/each}
    </ul>

    {#each problems as problem}<p class="error">{problem}</p>{/each}
    <div class="row end">
      <button type="button" onclick={oncancel}>{t('common.cancel')}</button>
      <button class="primary" type="submit" disabled={busy}>{t('common.save')}</button>
    </div>
  </form>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: var(--sobreposicao);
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
