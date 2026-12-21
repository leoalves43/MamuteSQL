<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './api';
  import { constraintKind } from './constraintKind';
  import { t } from './i18n/index.svelte';
  import type { TableDef } from './types';

  interface Props {
    schema: string;
    table: string;
    session: () => Promise<string>;
  }
  let { schema, table, session }: Props = $props();

  let definition = $state.raw<TableDef | null>(null);
  let failure = $state('');

  // Read on each visit, so it is never older than the last change.
  onMount(async () => {
    try {
      definition = await api.tableDefinition(await session(), schema, table);
    } catch (error) {
      failure = String(error);
    }
  });
</script>

{#if failure}
  <pre class="failure">{failure}</pre>
{:else if !definition}
  <p class="muted">{t('tw.loading')}</p>
{:else}
  <div class="scroll">
    <h3>{t('tw.constraintList')}</h3>
    {#if definition.constraints.length === 0}
      <p class="muted">{t('tw.noConstraints')}</p>
    {:else}
      <table>
        <thead>
          <tr><th>{t('tw.name')}</th><th>{t('tw.kind')}</th><th>{t('tw.definition')}</th></tr>
        </thead>
        <tbody>
          {#each definition.constraints as constraint (constraint.name)}
            <tr>
              <td>{constraint.name}</td>
              <td>{t(`tw.kind.${constraintKind(constraint.definition)}`)}</td>
              <td class="long">{constraint.definition}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    <h3>{t('tw.indexes')}</h3>
    {#if definition.indexes.length === 0}
      <p class="muted">{t('tw.noIndexes')}</p>
    {:else}
      <table>
        <thead>
          <tr><th>{t('tw.name')}</th><th>{t('tw.definition')}</th></tr>
        </thead>
        <tbody>
          {#each definition.indexes as index (index.name)}
            <tr><td>{index.name}</td><td class="long">{index.definition}</td></tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </div>
{/if}

<style>
  .scroll {
    flex: 1 1 0;
    min-height: 0;
    overflow: auto;
    user-select: text;
  }
  h3,
  p {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    font-size: var(--size-base);
  }
  table {
    border-collapse: collapse;
    width: 100%;
    font-family: var(--font-code);
    font-size: var(--size-small);
  }
  th,
  td {
    text-align: left;
    padding: var(--space-1) var(--space-3);
    border-bottom: 1px solid var(--border-subtle);
    vertical-align: top;
  }
  th {
    color: var(--text-muted);
  }
  .long {
    white-space: pre-wrap;
  }
  .failure {
    margin: 0;
    padding: var(--space-3);
    color: var(--cor-erro);
    white-space: pre-wrap;
  }
</style>
