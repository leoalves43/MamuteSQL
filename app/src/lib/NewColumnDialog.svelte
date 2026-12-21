<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import { COMMON_TYPES, NewColumnForm } from './newColumn.svelte';

  interface Props {
    serverId: string;
    database: string;
    schema: string;
    table: string;
    session: () => Promise<string>;
    production: boolean;
    ondone: () => void;
    oncancel: () => void;
  }
  let { serverId, database, schema, table, session, production, ondone, oncancel }: Props =
    $props();

  const form = untrack(
    () =>
      new NewColumnForm(
        {
          script: async (column) => api.newColumnScript(await session(), schema, table, column),
          add: (column) => api.addColumn(serverId, database, schema, table, column),
        },
        table,
        production,
      ),
  );
  const title = $derived(t('nc.title', { table: `${schema}.${table}` }));

  // Typing must not query the server on every key.
  $effect(() => {
    JSON.stringify(form.column());
    const timer = setTimeout(() => untrack(() => void form.refresh()), 250);
    return () => clearTimeout(timer);
  });

  async function run() {
    if (await form.run()) ondone();
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={title}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      void run();
    }}
  >
    <h2>{title}</h2>
    <label>{t('nc.name')} <input bind:value={form.name} /></label>
    <label>{t('nc.type')} <input bind:value={form.typeName} list="column-types" /></label>
    <datalist id="column-types">
      {#each COMMON_TYPES as type (type)}<option value={type}></option>{/each}
    </datalist>
    <label>{t('nc.default')} <input bind:value={form.defaultValue} /></label>
    <label class="check">
      <input type="checkbox" bind:checked={form.nullable} />
      {t('nc.nullable')}
    </label>
    {#if form.defaultValue.trim()}<p class="muted">{t('nc.defaultWarning')}</p>{/if}
    {#if form.script}
      <span class="muted">{t('nc.sql')}</span>
      <pre>{form.script.sql}</pre>
    {/if}
    {#if form.needsTypedName}
      <label>{t('nc.typeName', { table })} <input bind:value={form.typed} /></label>
    {/if}
    {#if form.error}<p class="error" role="alert">{form.error}</p>{/if}
    <div class="row">
      <button type="button" onclick={oncancel} disabled={form.busy}>{t('common.cancel')}</button>
      <button class="primary" type="submit" disabled={!form.canRun}>{t('nc.add')}</button>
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
    z-index: 3;
  }
  .dialog {
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: 480px;
    max-width: 90vw;
    max-height: 85vh;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: var(--size-base);
  }
  p {
    margin: 0;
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
  pre {
    margin: 0;
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    font-family: var(--font-code);
    font-size: var(--size-small);
    white-space: pre-wrap;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    justify-content: flex-end;
  }
  .error {
    color: var(--danger);
    white-space: pre-wrap;
  }
</style>
