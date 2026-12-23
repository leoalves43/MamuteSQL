<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import QueryBuilderColumns from './QueryBuilderColumns.svelte';
  import QueryBuilderFilters from './QueryBuilderFilters.svelte';
  import QueryBuilderJoins from './QueryBuilderJoins.svelte';
  import QueryBuilderTables from './QueryBuilderTables.svelte';
  import QueryBuilderUnions from './QueryBuilderUnions.svelte';
  import './queryBuilder.css';
  import { QueryBuilder } from './queryBuilder.svelte';
  import type { ServerEntry } from './types';

  interface Props {
    server: ServerEntry;
    database: string;
    schema: string;
    onscript: (title: string, sql: string) => void;
    onclose: () => void;
  }
  let { server, database, schema, onscript, onclose }: Props = $props();

  const builder = untrack(
    () =>
      new QueryBuilder(
        {
          schemas: () => api.compareSchemaNames(server.id, database),
          load: (name) => api.erDiagram(server.id, database, name, true),
        },
        schema,
      ),
  );

  function open() {
    onscript(t('qb.tab'), builder.sql);
    onclose();
  }

  onMount(() => void builder.load());
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('qb.title', { schema })}>
  <div class="dialog">
    <div class="bar">
      <h2>{t('qb.title', { schema })}</h2>
      <span class="grow"></span>
      <button class="primary" disabled={!builder.sql} onclick={open}>{t('qb.open')}</button>
      <button onclick={onclose}>{t('common.close')}</button>
    </div>
    {#if builder.error}<p class="error" role="alert">{builder.error}</p>{/if}
    <div class="body">
      <nav>
        <select
          value={builder.browsing}
          onchange={(event) => void builder.browse(event.currentTarget.value)}
          aria-label={t('qb.schema')}
        >
          {#each builder.schemas as name (name)}<option>{name}</option>{/each}
        </select>
        <input
          type="search"
          bind:value={builder.filter}
          placeholder={t('qb.find')}
          aria-label={t('qb.find')}
        />
        {#if !builder.browsing && !builder.error}<p class="muted">{t('er.loading')}</p>{/if}
        <button class="pick" onclick={() => builder.addSubquery()}>{t('qb.addSubquery')}</button>
        {#each builder.available as table (table.name)}
          <button class="pick" onclick={() => builder.addTable(table.name)}>
            + {table.name}
            {#if table.kind && table.kind !== 'table'}
              <span class="muted">{t(`qb.kind.${table.kind}`)}</span>
            {/if}
          </button>
        {/each}
      </nav>
      <section>
        {#if builder.path.length > 0}
          <div class="qb-row">
            <button class="compact" onclick={() => builder.back(builder.path.length - 1)}>
              ← {t('qb.back')}
            </button>
            <button class="compact" onclick={() => builder.back(0)}>{t('qb.main')}</button>
            {#each builder.path as step, depth (depth)}
              <span>› {t(`qb.step.${step.kind}`, { name: step.label })}</span>
            {/each}
          </div>
        {/if}
        {#if builder.design.tables.length === 0}
          <p class="muted">{t('qb.start')}</p>
        {:else}
          <p class="muted">{t('qb.columnsHint')}</p>
          <!-- Keyed: another query of the tree gets fresh controls, not the previous values. -->
          {#key builder.design}
            <QueryBuilderTables {builder} />
            <QueryBuilderJoins {builder} />
            <QueryBuilderColumns {builder} />
            <QueryBuilderFilters {builder} />
            {#if builder.path.length === 0}<QueryBuilderUnions {builder} />{/if}
          {/key}
        {/if}
        {#if builder.sql}<pre aria-label={t('qb.sql')}>{builder.sql}</pre>{/if}
      </section>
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
    gap: var(--space-2);
    padding: var(--space-3);
    width: 92vw;
    height: 90vh;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  h2 {
    margin: 0;
    font-size: var(--size-base);
  }
  .grow {
    flex: 1;
  }
  .body {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr);
    gap: var(--space-3);
  }
  nav,
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    overflow: auto;
  }
  .pick {
    text-align: left;
    flex-shrink: 0;
  }
  pre {
    margin: 0;
    flex-shrink: 0;
    padding: var(--space-2);
    background: var(--bg-base);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    font-family: var(--font-code);
    overflow: auto;
  }
  p {
    margin: 0;
  }
  .muted {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
