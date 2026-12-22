<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from './api';
  import { CopyForm } from './copy.svelte';
  import CopyTableList from './CopyTableList.svelte';
  import { t } from './i18n/index.svelte';
  import type { ServerEntry } from './types';

  interface Props {
    server: ServerEntry;
    database: string;
    schema: string;
    onclose: () => void;
  }
  let { server, database, schema, onclose }: Props = $props();

  // One dialog per request, so the props are read once.
  const form = untrack(
    () =>
      new CopyForm(
        {
          schemaNames: (name) => api.compareSchemaNames(server.id, name),
          tableNames: (name, from) => api.copyTableNames(server.id, name, from),
          preview: (request) => api.copyPreview(request),
          run: (id, request, confirm, onProgress) => api.copyRun(id, request, confirm, onProgress),
          cancel: (id) => api.copyCancel(id),
        },
        {
          serverId: server.id,
          databases: server.databases.map((entry) => entry.name),
          source: { database, schema },
          readOnly: server.read_only,
          production: server.environment === 'prod',
        },
      ),
  );

  void form.loadTables();
  $effect(() => void form.loadSchemas(form.target.database));

  const percent = $derived(
    form.progress && form.progress.total > 0
      ? Math.min(100, Math.round((form.progress.done / form.progress.total) * 100))
      : 0,
  );
  const copiedRows = $derived(form.copied.reduce((sum, table) => sum + table.rows, 0));
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('cp.title', { schema })}>
  <div class="dialog">
    <h2>{t('cp.title', { schema })}</h2>
    {#if form.stage === 'done'}
      <p role="status">
        {t('cp.done', { tables: form.copied.length, rows: copiedRows, seconds: form.seconds })}
      </p>
      <ul class="summary">
        {#each form.copied as table (table.table)}
          <li><span class="name">{table.table}</span> {t('cp.rows', { count: table.rows })}</li>
        {/each}
      </ul>
    {:else if form.stage === 'running'}
      <p role="status">
        {form.progress
          ? t('cp.running', {
              table: form.progress.table,
              done: form.progress.done,
              total: form.progress.total,
            })
          : t('cp.starting')}
      </p>
      <progress max="100" value={percent}></progress>
    {:else}
      {#if form.context.readOnly}<p class="error" role="alert">{t('cp.readOnly')}</p>{/if}
      <fieldset>
        <legend>{t('cp.target')}</legend>
        <label>
          {t('cp.database')}
          <select
            bind:value={form.target.database}
            onchange={() => {
              form.target.schema = '';
              form.forget();
            }}
          >
            {#each form.context.databases as name (name)}<option value={name}>{name}</option>{/each}
          </select>
        </label>
        <label>
          {t('cp.schema')}
          <select bind:value={form.target.schema} onchange={() => form.forget()}>
            <option value="">{t('cp.pick')}</option>
            {#each form.schemas[form.target.database] ?? [] as name (name)}
              <option value={name}>{name}</option>
            {/each}
          </select>
        </label>
      </fieldset>
      <h3>{t('cp.tables')}</h3>
      <CopyTableList {form} />
      <div class="options">
        <label>
          <input
            type="checkbox"
            bind:checked={form.options.include_data}
            onchange={() => form.forget()}
          />
          {t('cp.data')}
        </label>
        <label>
          <input
            type="checkbox"
            bind:checked={form.options.include_keys}
            onchange={() => form.forget()}
          />
          {t('cp.keys')}
        </label>
        <label>
          <input
            type="checkbox"
            disabled={!form.options.include_keys}
            bind:checked={form.options.include_foreign_keys}
            onchange={() => form.forget()}
          />
          {t('cp.fks')}
        </label>
      </div>
      {#if form.preview}
        <div class="review">
          <p>
            {t('cp.total', {
              tables: form.preview.tables.filter((table) => !table.conflict).length,
              rows: form.rowsToCopy,
            })}
          </p>
          <ul class="summary">
            {#each form.preview.tables as table (table.source)}
              <li>
                <span class="name">{table.target}</span>
                {table.conflict ? t('cp.skipped') : t('cp.rows', { count: table.rows })}
              </li>
            {/each}
          </ul>
          {#each form.preview.notes as note (note)}<p class="muted">{note}</p>{/each}
          <h3>{t('cp.sql')}</h3>
          <textarea readonly rows="7" aria-label={t('cp.sql')} value={form.preview.sql}></textarea>
          {#if form.context.production}
            <p class="error">{t('cp.prod', { schema: form.target.schema })}</p>
            <input aria-label={t('cp.confirmAria')} bind:value={form.confirmText} />
          {/if}
        </div>
      {:else}
        <p class="muted">{t('cp.hint')}</p>
      {/if}
    {/if}
    {#if form.error}<p class="error" role="alert">{form.error}</p>{/if}
    <div class="row end">
      {#if form.stage === 'running'}
        <button onclick={() => void form.cancel()}>{t('cp.cancel')}</button>
      {:else}
        <button onclick={onclose}>{t('common.close')}</button>
      {/if}
      {#if form.stage === 'choose'}
        <button disabled={!form.canReview} onclick={() => void form.review()}>
          {form.busy ? t('cp.reviewing') : t('cp.review')}
        </button>
        <button class="primary" disabled={!form.canRun} onclick={() => void form.run()}>
          {t('cp.run')}
        </button>
      {/if}
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: var(--sobreposicao);
    display: grid;
    place-items: center;
    z-index: 3;
  }
  .dialog {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    width: min(720px, 95vw);
    max-height: 90vh;
    overflow: auto;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2,
  h3 {
    margin: 0;
  }
  h3 {
    font-size: var(--size-base);
  }
  fieldset {
    display: flex;
    gap: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
  }
  fieldset label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    flex: 1;
  }
  .options {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .summary {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .summary li {
    display: flex;
    justify-content: space-between;
    border-bottom: 1px solid var(--border-subtle);
    min-height: var(--row-height);
    align-items: center;
  }
  .name,
  textarea {
    font-family: var(--font-code);
  }
  textarea {
    background: var(--bg-base);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    width: 100%;
    box-sizing: border-box;
  }
  progress {
    width: 100%;
  }
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .end {
    justify-content: flex-end;
  }
  .muted {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
