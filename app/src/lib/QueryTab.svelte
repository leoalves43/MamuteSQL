<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import { api } from './api';
  import { createEditor, type EditorHandle } from './editor';
  import AiPanel from './AiPanel.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import { CellEdits } from './cellEdits.svelte';
  import EditBar from './EditBar.svelte';
  import { tabEditBackend } from './tabEditBackend';
  import ExportDialog from './ExportDialog.svelte';
  import type { ExportChoice } from './exportFormat';
  import { exportRun } from './exportRun';
  import RunningIndicator from './RunningIndicator.svelte';
  import RunStatusBar from './RunStatusBar.svelte';
  import { describeCount } from './runStatus';
  import ParamsDialog from './ParamsDialog.svelte';
  import { describeFinding } from './risks';
  import DropdownMenu from './DropdownMenu.svelte';
  import type { MenuEntry } from './menu';
  import SearchPathBar from './SearchPathBar.svelte';
  import { loadableSchemas } from './searchPath';
  import { buildSqlSchema } from './sqlSchema';
  import type { QueryTab } from './tabs';
  import type { Environment, Finding, ParamValue, QueryOutcome, ResultFilter } from './types';
  import { formatSql } from './sqlFormat';
  import { keyLabel, type Keybindings } from './keymap';
  import type { LogEntry } from './queryLog';
  import OutcomeView from './OutcomeView.svelte';
  import { AiAssistant } from './aiAssistant.svelte';
  import { ResultFiltering } from './resultFiltering.svelte';
  import ScriptPane from './ScriptPane.svelte';
  import TabBadges from './TabBadges.svelte';
  import type { UnsavedChanges } from './unsavedChanges.svelte';
  import { explainSql, parsePlan, type Plan, type PlanMode } from './planTree';

  interface Props {
    tab: QueryTab;
    active: boolean;
    prefix: string;
    keys: Keybindings;
    environment?: Environment;
    readOnly?: boolean;
    unsaved: UnsavedChanges;
    onsql: (sql: string) => void;
    onlogged: (entry: LogEntry) => void;
  }
  let {
    tab,
    active,
    prefix,
    keys,
    environment,
    readOnly = false,
    unsaved,
    onsql,
    onlogged,
  }: Props = $props();

  let host: HTMLDivElement;
  let editor: EditorHandle | undefined;
  let sessionId: string | undefined;
  let sessionPromise: Promise<string> | undefined;
  let searchPath = $state<string[]>([]);
  let allSchemas = $state<string[]>([]);

  type Run = { sql: string; values: Record<string, ParamValue> };
  let running = $state(false);
  let runningSince = $state(0);
  let scriptMs = $state<number | null>(null);
  let error = $state('');
  let outcome = $state<QueryOutcome | null>(null);
  let shownSet = $state(0);
  let asking = $state<{ sql: string; names: string[] } | null>(null);
  let lastValues = $state<Record<string, ParamValue>>({});
  // The statement behind the visible result: export runs it again to get every row.
  let lastRun = $state<Run | null>(null);
  let planMode = $state<PlanMode | null>(null);
  let scriptMode = $state(false);
  let scriptActive = $state(false);
  let scriptPane = $state<ScriptPane>();
  let plan = $state<Plan | null>(null);
  let analyzing = $state<Run | null>(null);
  let exporting = $state(false);
  let exported = $state<{ rows: number; path: string } | null>(null);
  let confirming = $state<(Run & { findings: Finding[] }) | null>(null);

  const releaseEdits = () => unsaved.confirm([tab.id]);
  const filtering = new ResultFiltering(runFiltered, releaseEdits);
  const ai = new AiAssistant();
  const edits = new CellEdits(
    tabEditBackend(api, {
      serverId: untrack(() => tab.serverId),
      database: untrack(() => tab.database),
      prefix: untrack(() => prefix),
      session: () => connect(),
      lastRun: lastRunOrFail,
      reload: () => reloadResult(),
    }),
  );
  onDestroy(
    untrack(() => unsaved).register(
      untrack(() => tab.id),
      edits,
    ),
  );
  let current = $derived(filtering.set ?? outcome?.sets[shownSet]);
  let busy = $derived(running || filtering.busy);

  $effect.pre(() => {
    if (busy) runningSince = Date.now();
  });

  function lastRunOrFail() {
    if (!lastRun) throw new Error('expected a previous run, got none');
    return lastRun;
  }

  async function runFiltered(filter: ResultFilter): Promise<QueryOutcome> {
    const run = lastRunOrFail();
    return api.runQuery(await connect(), run.sql, prefix, run.values, filter);
  }

  /** After saving edits: the rows as the server now has them, under the same filter. */
  async function reloadResult() {
    const run = lastRunOrFail();
    outcome = await api.runQuery(await connect(), run.sql, prefix, run.values);
    await filtering.apply(filtering.applied);
  }

  onMount(() => {
    // svelte-ignore state_referenced_locally
    editor = createEditor(host, {
      doc: tab.sql,
      keys,
      onChange: onsql,
      onRun: requestRun,
      onFormat: formatEditor,
    });
  });

  $effect(() => editor?.setKeys(keys));

  function formatEditor() {
    if (editor) editor.setText(formatSql(editor.text(), prefix));
  }

  onDestroy(() => {
    editor?.destroy();
    if (sessionId) void api.closeSession(sessionId);
  });

  $effect(() => {
    if (!active) return;
    editor?.focus();
    // Connect when the tab is first shown, so restoring five tabs does not open five connections.
    void connect().catch((failure) => (error = String(failure)));
  });

  /** One session per tab, opened once; also loads the schema info the toolbar and autocomplete use. */
  function connect(): Promise<string> {
    sessionPromise ??= openAndLoad().catch((failure) => {
      sessionPromise = undefined;
      throw failure;
    });
    return sessionPromise;
  }

  async function openAndLoad(): Promise<string> {
    const id = await api.openSession(tab.serverId, tab.database);
    sessionId = id;
    [allSchemas, searchPath] = await Promise.all([api.listSchemas(id), api.getSearchPath(id)]);
    await refreshAutocomplete(id);
    return id;
  }

  async function refreshAutocomplete(id: string) {
    const tables = await api.listColumns(id, loadableSchemas(searchPath, allSchemas));
    editor?.setSchema(buildSqlSchema(tables, searchPath));
  }

  async function changeSearchPath(path: string[]) {
    try {
      const id = await connect();
      await api.setSearchPath(id, path);
      searchPath = await api.getSearchPath(id);
      await refreshAutocomplete(id);
    } catch (failure) {
      error = String(failure);
    }
  }

  const requestRun = () => startRun(null);
  const requestPlan = (mode: PlanMode) => startRun(mode);
  const planEntries = $derived<MenuEntry[]>([
    { kind: 'item', id: 'explain', label: t('q.explain'), onselect: () => requestPlan('explain') },
    { kind: 'item', id: 'analyze', label: t('q.analyze'), onselect: () => requestPlan('analyze') },
  ]);
  const requestScript = () => startRun(null, true);

  async function startRun(mode: PlanMode | null, script = false) {
    planMode = mode;
    scriptMode = script;
    const sql = editor?.sqlToRun().trim() ?? '';
    if (busy || !sql) return;
    try {
      const names = await api.queryParams(sql, prefix);
      if (names.length > 0) asking = { sql, names };
      else await guardedExecute(sql, {});
    } catch (failure) {
      error = String(failure);
    }
  }

  /** Asks for confirmation first when the SQL could wipe data by accident. */
  async function guardedExecute(sql: string, values: Record<string, ParamValue>) {
    try {
      const findings = await api.checkSql(sql);
      if (findings.length > 0) confirming = { sql, values, findings };
      else if (planMode === 'analyze') analyzing = { sql, values };
      else await execute(sql, values);
    } catch (failure) {
      error = String(failure);
    }
  }

  /** Runs what a confirmation dialog was holding. */
  async function confirmedRun(pending: Run | null) {
    analyzing = confirming = null;
    if (pending) await execute(pending.sql, pending.values);
  }

  async function executeScript(sql: string, values: Record<string, ParamValue>) {
    running = true;
    error = '';
    outcome = null;
    plan = null;
    scriptActive = true;
    edits.reset();
    filtering.reset();
    scriptMs = null;
    await tick();
    const startedAt = Date.now();
    try {
      await scriptPane?.run(sql, values);
      scriptMs = Date.now() - startedAt;
    } catch (failure) {
      scriptActive = false;
      error = String(failure);
    } finally {
      running = false;
    }
  }

  async function execute(sql: string, values: Record<string, ParamValue>) {
    if (!(await releaseEdits())) return;
    if (scriptMode) return executeScript(sql, values);
    scriptActive = false;
    running = true;
    error = '';
    // Before the run: a failed one must not leave old filtered rows on screen or exportable.
    edits.reset();
    filtering.reset();
    const startedAt = Date.now();
    let ok = true;
    try {
      const id = await connect();
      outcome = await api.runQuery(id, planMode ? explainSql(sql, planMode) : sql, prefix, values);
      plan = planMode ? parsePlan(outcome.sets[0]?.rows[0]?.[0] ?? null) : null;
      lastRun = { sql, values };
      exported = null;
      shownSet = 0;
    } catch (failure) {
      outcome = null;
      plan = null;
      error = String(failure);
      ok = false;
    } finally {
      running = false;
      onlogged({ sql, at: startedAt, elapsedMs: Date.now() - startedAt, ok });
    }
  }

  async function runWithValues(values: Record<string, ParamValue>) {
    const pending = asking;
    asking = null;
    lastValues = values;
    if (pending) await guardedExecute(pending.sql, values);
  }

  async function exportResult(choice: ExportChoice) {
    exporting = false;
    if (!lastRun) return;
    try {
      const summary = await exportRun(api, {
        session: connect,
        sql: lastRun.sql,
        prefix,
        values: lastRun.values,
        filter: filtering.applied,
        title: tab.title,
        choice,
        rerunRefusal: t('q.exportRerun'),
      });
      if (summary) exported = { rows: summary.rows, path: summary.path };
    } catch (failure) {
      exported = null;
      error = String(failure);
    }
  }

  const askAi = (task: string) =>
    ai.ask(task, connect, () => ({
      current_sql: editor?.text() ?? '',
      last_error: error || null,
    }));

  function cancel() {
    scriptPane?.cancel();
    return sessionId ? api.cancelQuery(sessionId) : Promise.resolve();
  }
</script>

<section class="pane {environment ?? ''}" hidden={!active}>
  {#if ai.open}
    <AiPanel
      providers={ai.providers}
      providerId={ai.providerId}
      busy={ai.busy}
      reply={ai.reply}
      error={ai.error}
      onprovider={(id) => ai.choose(id)}
      onask={askAi}
      oninsert={(sql) => {
        editor?.setText(sql);
        editor?.focus();
      }}
      onclose={() => (ai.open = false)}
    />
  {/if}
  <div class="toolbar" role="toolbar">
    <button
      class="primary"
      onclick={requestRun}
      disabled={busy}
      title={t('q.hint', { key: keyLabel(keys.run) })}
    >
      {t('q.run')}
    </button>
    <button onclick={cancel} disabled={!busy}>{t('q.cancel')}</button>
    <button onclick={formatEditor}>{t('q.format')}</button>
    <button onclick={requestScript} disabled={busy}>{t('q.runScript')}</button>
    <DropdownMenu entries={planEntries} ariaLabel={t('q.planAria')} disabled={busy}>
      {t('q.plan')} ▾
    </DropdownMenu>
    <button onclick={() => ai.toggle()} aria-pressed={ai.open}>{t('ai.title')}</button>
    <TabBadges {environment} {readOnly} />
    <span class="spacer"></span>
    <SearchPathBar path={searchPath} schemas={allSchemas} onchange={changeSearchPath} />
  </div>
  <div class="editor" bind:this={host}></div>
  {#if running || scriptActive || error || outcome}
    <div class="results">
      {#if scriptActive}
        <ScriptPane
          bind:this={scriptPane}
          {connect}
          {prefix}
          onfocusstatement={(from, to) => editor?.select(from, to)}
          {onlogged}
        />
      {:else if running}
        <div class="centred"><RunningIndicator since={runningSince} /></div>
      {:else if error}
        <pre class="error">{error}</pre>
      {:else if outcome}
        <OutcomeView
          {outcome}
          {plan}
          {shownSet}
          {filtering}
          actions={resultActions}
          {edits}
          onshow={(index) => (shownSet = index)}
        />
        {#if !plan && current && current.columns.length === 0}
          <div class="centred">{describeCount(current)}</div>
        {/if}
      {/if}
    </div>
  {/if}
  <RunStatusBar
    since={busy ? runningSince : null}
    scriptMs={scriptActive ? scriptMs : null}
    finished={current && outcome ? { elapsedMs: outcome.elapsed_ms, set: current, exported } : null}
  />
</section>

{#snippet resultActions()}
  <EditBar {edits} />
  <button class="compact" onclick={() => (exporting = true)} disabled={busy}>
    {t('q.export')}
  </button>
{/snippet}

{#if analyzing}
  <ConfirmDialog
    title={t('q.analyzeTitle')}
    lines={[t('q.analyzeLine1'), t('q.analyzeLine2')]}
    confirmLabel={t('q.analyzeConfirm')}
    onconfirm={() => confirmedRun(analyzing)}
    oncancel={() => (analyzing = null)}
  />
{/if}
{#if exporting}
  <ExportDialog onexport={exportResult} oncancel={() => (exporting = false)} />
{/if}

{#if confirming}
  <ConfirmDialog
    title={t('q.runAnywayTitle')}
    lines={confirming.findings.map(describeFinding)}
    confirmLabel={t('q.runAnyway')}
    onconfirm={() => confirmedRun(confirming)}
    oncancel={() => (confirming = null)}
  />
{/if}

{#if asking}
  <ParamsDialog
    names={asking.names}
    initial={lastValues}
    onrun={runWithValues}
    oncancel={() => (asking = null)}
  />
{/if}

<style>
  .pane {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }
  .pane[hidden] {
    display: none;
  }
  .pane.prod {
    box-shadow: inset 0 3px 0 var(--env-prod);
  }
  .pane.staging {
    box-shadow: inset 0 3px 0 var(--env-staging);
  }
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-bottom: 1px solid var(--border-subtle);
  }
  .toolbar :global(button) {
    white-space: nowrap;
  }
  .spacer {
    flex: 1;
  }
  .centred {
    flex: 1;
    display: grid;
    place-items: center;
    color: var(--text-muted);
  }
  .editor {
    flex: 1;
    min-height: 120px;
    overflow: hidden;
  }
  .results {
    height: 40%;
    min-height: 80px;
    border-top: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .results > :global(.grid) {
    flex: 1;
  }
  .error {
    margin: 0;
    padding: var(--space-3);
    color: var(--danger);
    font-family: var(--font-code);
    white-space: pre-wrap;
    overflow: auto;
  }
</style>
