<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { api } from './api';
  import { BackupForm, TransferRun } from './backup.svelte';
  import type { DumpRequest } from './backupApi';
  import { t } from './i18n/index.svelte';
  import TransferShell from './TransferShell.svelte';
  import type { TransferRequest } from './transferRequest.svelte';

  interface Props {
    request: TransferRequest;
    onclose: () => void;
  }
  let { request, onclose }: Props = $props();
  // One dialog per request (the host keys it), so it is read once.
  const asked = untrack(() => request);

  const run = new TransferRun(api.transfer, localStorage);
  const form = new BackupForm(
    {
      serverId: asked.server.id,
      database: asked.database,
      production: asked.server.environment === 'prod',
    },
    run,
    asked.schema,
  );
  let schemas = $state<string[]>([]);
  let wholeDatabase = $state(asked.schema === null);
  let loadError = $state('');

  async function loadSchemas() {
    try {
      const session = await api.openSession(asked.server.id, asked.database);
      schemas = await api.listSchemas(session);
      await api.closeSession(session);
    } catch (failure) {
      loadError = String(failure);
    }
  }

  async function pickFile() {
    const picked = await api.pickSavePath(form.defaultName, form.extension);
    if (picked) form.file = picked;
  }

  function chooseWhole(whole: boolean) {
    wholeDatabase = whole;
    if (whole) form.schemas = [];
  }

  onMount(() => void loadSchemas());
</script>

<TransferShell
  title={t('bk.backupTitle', { database: request.database })}
  {run}
  runLabel={t('bk.runBackup')}
  canRun={form.canRun && (wholeDatabase || form.schemas.length > 0)}
  success={t('bk.backupDone', { file: form.file })}
  onrun={() => void form.start()}
  {onclose}
>
  <label>
    {t('bk.format')}
    <select
      value={form.format}
      onchange={(event) => form.setFormat(event.currentTarget.value as DumpRequest['format'])}
    >
      <option value="custom">{t('bk.formatDump')}</option>
      <option value="plain">{t('bk.formatSql')}</option>
    </select>
  </label>
  <label>
    {t('bk.content')}
    <select bind:value={form.content}>
      <option value="everything">{t('bk.everything')}</option>
      <option value="structure_only">{t('bk.structureOnly')}</option>
      <option value="data_only">{t('bk.dataOnly')}</option>
    </select>
  </label>
  <label class="check">
    <input type="radio" checked={wholeDatabase} onchange={() => chooseWhole(true)} />
    {t('bk.wholeDatabase')}
  </label>
  <label class="check">
    <input type="radio" checked={!wholeDatabase} onchange={() => chooseWhole(false)} />
    {t('bk.someSchemas')}
  </label>
  {#if !wholeDatabase}
    <div class="schemas">
      {#each schemas as schema (schema)}
        <label class="check">
          <input
            type="checkbox"
            checked={form.schemas.includes(schema)}
            onchange={() => form.toggleSchema(schema)}
          />
          {schema}
        </label>
      {/each}
    </div>
  {/if}
  {#if loadError}<p class="error">{loadError}</p>{/if}
  <div class="file">
    <button type="button" onclick={pickFile}>{t('bk.pickTarget')}</button>
    <span>{form.file}</span>
  </div>
</TransferShell>

<style>
  .schemas {
    max-height: 20vh;
    overflow: auto;
    padding-left: var(--space-5);
  }
</style>
