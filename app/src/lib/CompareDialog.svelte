<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from './api';
  import { CompareForm } from './compare.svelte';
  import CompareDiffList from './CompareDiffList.svelte';
  import { t } from './i18n/index.svelte';
  import type { ServerEntry } from './types';

  interface Props {
    server: ServerEntry;
    database: string;
    /** Set when asked from a schema: it starts as the source. */
    schema: string | null;
    onscript: (title: string, sql: string) => void;
    onclose: () => void;
  }
  let { server, database, schema, onscript, onclose }: Props = $props();

  // One dialog per request, so the props are read once.
  const form = untrack(
    () =>
      new CompareForm(
        {
          schemaNames: (name) => api.compareSchemaNames(server.id, name),
          compare: (source, target) => api.compareSchemas(server.id, source, target),
          script: (target, chosen) => api.compareScript(target, chosen),
        },
        server.databases.map((entry) => entry.name),
        { database, schema: schema ?? '' },
      ),
  );

  $effect(() => void form.loadSchemas(form.source.database));
  $effect(() => void form.loadSchemas(form.target.database));

  async function openScript() {
    const sql = await form.script();
    if (sql === null) return;
    const title = t('cmp.scriptTab', { source: form.source.schema, target: form.target.schema });
    onscript(title, sql);
    onclose();
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('cmp.title')}>
  <div class="dialog">
    <h2>{t('cmp.title')}</h2>
    <div class="pickers">
      {#each [{ side: form.source, label: t('cmp.source') }, { side: form.target, label: t('cmp.target') }] as picker (picker.label)}
        <fieldset>
          <legend>{picker.label}</legend>
          <label>
            {t('cmp.database')}
            <select
              bind:value={picker.side.database}
              onchange={() => {
                picker.side.schema = '';
                form.forget();
              }}
            >
              {#each form.databases as name (name)}<option value={name}>{name}</option>{/each}
            </select>
          </label>
          <label>
            {t('cmp.schema')}
            <select bind:value={picker.side.schema} onchange={() => form.forget()}>
              <option value="">{t('cmp.pick')}</option>
              {#each form.schemas[picker.side.database] ?? [] as name (name)}
                <option value={name}>{name}</option>
              {/each}
            </select>
          </label>
        </fieldset>
      {/each}
    </div>
    <div class="row">
      <button class="primary" disabled={!form.canCompare} onclick={() => void form.compare()}>
        {form.busy ? t('cmp.running') : t('cmp.run')}
      </button>
      <span class="muted">{t('cmp.hint')}</span>
    </div>
    {#if form.error}<p class="error" role="alert">{form.error}</p>{/if}
    <div class="result">
      {#if form.differences && form.differences.length === 0}
        <p class="muted">{t('cmp.none')}</p>
      {:else if form.differences}
        <p class="muted">
          {t('cmp.summary', { count: form.differences.length, ticked: form.chosen.length })}
        </p>
        <CompareDiffList {form} />
      {/if}
    </div>
    <div class="row end">
      <button onclick={onclose}>{t('common.close')}</button>
      <button class="primary" disabled={form.chosen.length === 0} onclick={() => void openScript()}>
        {t('cmp.script')}
      </button>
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
    width: min(960px, 95vw);
    max-height: 90vh;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2 {
    margin: 0;
  }
  .pickers {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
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
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .end {
    justify-content: flex-end;
  }
  .result {
    overflow: auto;
    min-height: 6em;
  }
  .muted {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
