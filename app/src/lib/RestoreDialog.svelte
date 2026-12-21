<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from './api';
  import { RestoreForm, TransferRun } from './backup.svelte';
  import { serverLabel } from './connectionForm';
  import { t } from './i18n/index.svelte';
  import TransferShell from './TransferShell.svelte';
  import type { TransferRequest } from './transferRequest.svelte';

  interface Props {
    request: TransferRequest;
    /** A database was created and restored: the tree should show it. */
    oncreated: (database: string) => void;
    onclose: () => void;
  }
  let { request, oncreated, onclose }: Props = $props();
  // One dialog per request (the host keys it), so it is read once.
  const asked = untrack(() => request);

  const run = new TransferRun(api.transfer, localStorage);
  const form = new RestoreForm(
    {
      serverId: asked.server.id,
      database: asked.database,
      production: asked.server.environment === 'prod',
    },
    run,
  );

  async function pickFile() {
    const picked = await api.transfer.pickRestoreFile();
    if (picked) form.file = picked;
  }

  async function restore() {
    const created = form.intoNew;
    const database = await form.start();
    if (database && created) oncreated(database);
  }

  const success = $derived(
    form.errors > 0 ? t('bk.restoredWithErrors', { count: form.errors }) : t('bk.restoreDone'),
  );
</script>

<TransferShell
  title={t('bk.restoreTitle', { server: serverLabel(request.server) })}
  {run}
  runLabel={t('bk.runRestore')}
  canRun={form.canRun}
  danger={!form.intoNew}
  {success}
  onrun={() => void restore()}
  {onclose}
>
  <div class="file">
    <button type="button" onclick={pickFile}>{t('bk.pickSource')}</button>
    <span>{form.file}</span>
  </div>
  <label class="check">
    <input type="radio" checked={form.intoNew} onchange={() => (form.intoNew = true)} />
    {t('bk.intoNew')}
  </label>
  <label class="check">
    <input type="radio" checked={!form.intoNew} onchange={() => (form.intoNew = false)} />
    {t('bk.intoExisting', { database: request.database })}
  </label>
  {#if form.intoNew}
    <label>{t('bk.newName')} <input bind:value={form.newName} /></label>
  {:else}
    <p class="error">{t('bk.destroyWarning')}</p>
  {/if}
  <label class="check">
    <input type="checkbox" bind:checked={form.allOrNothing} />
    {t('bk.allOrNothing')}
  </label>
  {#if form.canClean}
    <label class="check">
      <input type="checkbox" bind:checked={form.clean} />
      {t('bk.clean')}
    </label>
  {/if}
  {#if form.file && form.targetDatabase}
    <p>
      {t('bk.summary', {
        file: form.file,
        database: form.targetDatabase,
        server: serverLabel(request.server),
      })}
    </p>
    {#if form.needsTypedName}
      <label>
        {t('bk.typeName', { database: form.targetDatabase })}
        <input bind:value={form.typed} />
      </label>
    {/if}
  {/if}
</TransferShell>

<style>
  p {
    margin: 0;
  }
  .error {
    color: var(--danger);
  }
</style>
