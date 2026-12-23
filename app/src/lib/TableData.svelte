<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import { api } from './api';
  import { CellEdits } from './cellEdits.svelte';
  import DetailPanel from './DetailPanel.svelte';
  import { MasterDetail } from './detail.svelte';
  import { DetailSession } from './detailSession';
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
    /** Opens a table window, on the rows matching `condition` when given. */
    onopentable: (schema: string, name: string, condition: string) => void;
    /** A condition to apply as soon as the rows are in: this tab was opened on one row. */
    initialCondition?: string;
  }
  let props: Props = $props();
  // A table tab never changes its table, so the first values are the only ones.
  const { serverId, database, schema, table, session, key, tabId, unsaved, initialCondition } =
    untrack(() => props);
  const releaseEdits = () => unsaved.confirm([tabId]);

  const PREFIX = ':';
  const data = new TableData(
    {
      statement: async (filter) => api.tableDataSql(schema, table, await key(), filter),
      run: async (sql) => api.runQuery(await session(), sql, PREFIX, {}, undefined, 'grid'),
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

  const panel = new DetailSession(api, serverId, database);
  const detail = new MasterDetail({
    links: () => api.tableLinks(serverId, database, schema, table),
    condition: (columns, values, nullsMatch) => api.detailCondition(columns, values, nullsMatch),
    count: async (childSchema, child, condition) => {
      const sql = await api.detailCountSql(childSchema, child, condition);
      const outcome = await panel.run(sql);
      return Number(outcome.sets[0]?.rows[0]?.[0] ?? 0);
    },
    rows: async (childSchema, child, condition) => {
      const filter = { condition, columns: [] };
      const statement = await api.tableDataSql(childSchema, child, [], filter);
      const set = (await panel.run(statement.shown)).sets[0];
      if (!set) throw new Error(`expected rows of ${child}, got no result set`);
      return set;
    },
    abandon: () => panel.abandon(),
  });
  onDestroy(() => {
    void detail.setShown(false);
    panel.dispose();
  });

  function toggleDetail() {
    showingDetail = !showingDetail;
    void detail.setShown(showingDetail);
  }
  const HEIGHT_KEY = 'mamutesql.detailHeight';
  let showingDetail = $state(false);
  let detailHeight = $state(Number(localStorage.getItem(HEIGHT_KEY)) || 220);
  let keyed = $state(true);
  let exporting = $state(false);
  let notice = $state('');

  onMount(async () => {
    void detail.load();
    await data.load();
    if (initialCondition) {
      data.filtering.draft = initialCondition;
      await data.filtering.submitCondition();
    }
    keyed = await key().then(
      (columns) => columns.length > 0,
      () => true,
    );
  });

  /** Dragging the bar up makes the panel taller. */
  function resize(event: PointerEvent) {
    const bar = event.currentTarget as HTMLElement;
    const startY = event.clientY;
    const startHeight = detailHeight;
    const move = (next: PointerEvent) =>
      (detailHeight = Math.max(80, startHeight + startY - next.clientY));
    const stop = () => {
      bar.removeEventListener('pointermove', move);
      localStorage.setItem(HEIGHT_KEY, String(detailHeight));
    };
    bar.setPointerCapture(event.pointerId);
    bar.addEventListener('pointermove', move);
    bar.addEventListener('pointerup', stop, { once: true });
  }

  async function openRow(
    childSchema: string,
    child: string,
    columns: string[],
    row: (string | null)[],
  ) {
    const condition = await detail.pinRow(columns, row);
    if (condition) props.onopentable(childSchema, child, condition);
  }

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
  <VirtualGrid
    result={data.result}
    filtering={data.filtering}
    {edits}
    {actions}
    onselect={(row) =>
      void detail.select(row && data.result ? { columns: data.result.columns, values: row } : null)}
  />
  {#if showingDetail}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div class="resize" role="separator" aria-label={t('dt.resize')} onpointerdown={resize}></div>
    <div class="detail" style:height="{detailHeight}px">
      <DetailPanel {detail} onopen={props.onopentable} onopenrow={openRow} />
    </div>
  {/if}
{:else}
  <p class="notice">{t('tw.loading')}</p>
{/if}

{#snippet actions()}
  <EditBar {edits} />
  {#if detail.available}
    <button
      class="compact"
      aria-pressed={showingDetail}
      title={t('dt.toggleHint')}
      onclick={toggleDetail}
    >
      {t('dt.toggle')}
    </button>
  {/if}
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
  .resize {
    flex: 0 0 auto;
    height: 5px;
    cursor: row-resize;
    background: var(--border-subtle);
  }
  .detail {
    flex: 0 0 auto;
    min-height: 0;
    overflow: hidden;
  }
  .failure {
    margin: 0;
    padding: var(--space-2);
    color: var(--cor-erro);
    white-space: pre-wrap;
  }
</style>
