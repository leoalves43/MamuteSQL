<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from './api';
  import { language, t } from './i18n/index.svelte';
  import ImportOptions from './ImportOptions.svelte';
  import { ImportSession } from './importSession.svelte';
  import type { Environment, ImportTarget } from './types';

  interface Props {
    target: ImportTarget;
    path: string;
    environment: Environment;
    onclose: () => void;
  }
  let { target, path, environment, onclose }: Props = $props();

  const session = untrack(() => new ImportSession(api, target, path, language.value));
  let confirming = $state(false);
  let preview = $derived(session.preview);
  let names = $derived({ schema: target.schema, table: target.table });
  void session.refresh();

  function start() {
    if (environment === 'prod' && !confirming) return void (confirming = true);
    confirming = false;
    void session.run();
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('im.title', names)}>
  <div class="dialog">
    <h2>{t('im.title', names)}</h2>
    <p class="muted path">{path}</p>
    <ImportOptions {session} />
    {#if preview}
      <div class="preview">
        <table>
          <thead>
            <tr>
              {#each preview.headers as header, index}
                <th>
                  <span>{header}</span>
                  <select
                    value={preview.mapping[index] ?? ''}
                    onchange={(event) => session.map(index, event.currentTarget.value)}
                    aria-label={t('im.mapping', { column: header })}
                  >
                    <option value="">{t('im.ignore')}</option>
                    {#each preview.columns as column (column.name)}
                      <option value={column.name}>{column.name} ({column.type_name})</option>
                    {/each}
                  </select>
                </th>
              {/each}
            </tr>
          </thead>
          <tbody>
            {#each preview.rows as row}
              <tr>
                {#each preview.mapping as name}
                  {@const value = name ? row[preview.targets.indexOf(name)] : undefined}
                  <td class:null={value === null}>
                    {value === undefined ? '' : (value ?? 'NULL')}
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <p class="muted">{t('im.count', { count: preview.total_rows })}</p>
      {#each preview.problems as problem}<p class="error">{problem}</p>{/each}
    {/if}
    {#if session.error}<pre class="error">{session.error}</pre>{/if}
    {#if confirming}<p class="error">{t('im.prod', names)}</p>{/if}
    <div class="row">
      {#if session.loading}<span class="muted">{t('im.reading')}</span>{/if}
      {#if session.imported !== null}
        <span>{t('im.done', { count: session.imported })}</span>
        <button class="primary" onclick={onclose}>{t('common.close')}</button>
      {:else if session.running}
        <span class="muted">{t('im.running')}</span>
        <button onclick={() => session.cancel()}>{t('common.cancel')}</button>
      {:else}
        <button onclick={onclose}>{t('common.cancel')}</button>
        <button class={confirming ? 'danger' : 'primary'} onclick={start} disabled={!session.ready}>
          {confirming ? t('im.confirm') : t('im.import')}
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
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: min(900px, 94vw);
    max-height: 90vh;
    overflow: auto;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: var(--size-base);
  }
  p,
  pre {
    margin: 0;
    white-space: pre-wrap;
  }
  .path {
    overflow-wrap: anywhere;
  }
  .preview {
    flex: 1 1 0;
    min-height: 12rem;
    overflow: auto;
    border: 1px solid var(--border-subtle);
  }
  table {
    border-collapse: collapse;
    font-family: var(--font-code);
    font-size: var(--size-small);
  }
  th,
  td {
    text-align: left;
    padding: var(--space-1) var(--space-2);
    border: 1px solid var(--border-subtle);
    white-space: nowrap;
    max-width: 18rem;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  th {
    position: sticky;
    top: 0;
    background: var(--bg-raised);
  }
  th span {
    display: block;
  }
  .null {
    color: var(--text-muted);
    font-style: italic;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    justify-content: flex-end;
    align-items: center;
  }
  .error {
    color: var(--danger);
  }
</style>
