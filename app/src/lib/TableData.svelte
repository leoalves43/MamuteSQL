<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import { api } from './api';
  import { CellEdits } from './cellEdits.svelte';
  import EditBar from './EditBar.svelte';
  import ExportDialog from './ExportDialog.svelte';
  import type { ExportChoice } from './exportFormat';
  import { exportRun } from './exportRun';
  import { t } from './i18n/index.svelte';
  import { emptyFilter } from './resultFilter';
  import { tabEditBackend } from './tabEditBackend';
  import { TableData } from './tableRows.svelte';
  import type { UnsavedChanges } from './unsavedChanges.svelte';
  import VirtualGrid from './VirtualGrid.svelte';

  interface Props {
    serverId: string;
    database: string;
    schema: string;
    table: string;
    session: () => Promise<string>;
    /** Primary key columns, in key order. */
    key: () => Promise<string[]>;
    tabId: string;
    unsaved: UnsavedChanges;
  }
  let props: Props = $props();
  // A table tab never changes its table, so the first values are the only ones.
  const { serverId, database, schema, table, session, key, tabId, unsaved } = untrack(() => props);
  const releaseEdits = () => unsaved.confirm([tabId]);

  const PREFIX = ':';
  const data = new TableData(
    {
      statement: async (filter) => api.tableDataSql(schema, table, await key(), filter),
      run: async (sql) => api.runQuery(await session(), sql, PREFIX, {}),
    },
    releaseEdits,
  );
  const edits = new CellEdits(
    tabEditBackend(api, {
      serverId,
      database,
      prefix: PREFIX,
      session,
      lastRun: () => ({ sql: data.sql, values: {} }),
      reload: () => data.load(),
    }),
  );
  onDestroy(unsaved.register(tabId, edits));

  let keyed = $state(true);
  let exporting = $state(false);
  let notice = $state('');

  onMount(async () => {
    await data.load();
    keyed = await key().then(
      (columns) => columns.length > 0,
      () => true,
    );
  });

  async function refresh() {
    if (!(await releaseEdits())) return;
    edits.reset();
    void data.load();
  }

  async function exportRows(choice: ExportChoice) {
    exporting = false;
    try {
      const summary = await exportRun(api, {
        session,
        sql: await data.exportSql(),
        prefix: PREFIX,
        values: {},
        filter: emptyFilter(),
        title: table,
        choice,
        rerunRefusal: t('q.exportRerun'),
      });
      notice = summary ? t('q.exported', { rows: summary.rows, path: summary.path }) : '';
    } catch (failure) {
      notice = String(failure);
    }
  }
</script>

{#if !keyed}<p class="notice">{t('tw.noKey')}</p>{/if}
{#if data.result?.truncated || data.filtering.set?.truncated}
  <p class="notice">{t('tw.truncated')}</p>
{/if}
{#if notice}<p class="notice">{notice}</p>{/if}
{#if data.error}
  <pre class="failure">{data.error}</pre>
  <div><button onclick={refresh}>{t('tw.refresh')}</button></div>
{:else if data.result}
  <VirtualGrid result={data.result} filtering={data.filtering} {edits} {actions} />
{:else}
  <p class="notice">{t('tw.loading')}</p>
{/if}

{#snippet actions()}
  <EditBar {edits} />
  <button class="compact" onclick={refresh} disabled={data.loading}>
    {t('tw.refresh')}
  </button>
  <button class="compact" onclick={() => (exporting = true)} disabled={data.loading}>
    {t('q.export')}
  </button>
{/snippet}

{#if exporting}
  <ExportDialog onexport={exportRows} oncancel={() => (exporting = false)} />
{/if}

<style>
  .notice {
    margin: 0;
    padding: var(--space-1) var(--space-2);
    color: var(--text-muted);
    font-size: var(--size-small);
  }
  .failure {
    margin: 0;
    padding: var(--space-2);
    color: var(--cor-erro);
    white-space: pre-wrap;
  }
</style>
