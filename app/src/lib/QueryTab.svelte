<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { onDestroy, onMount, tick } from 'svelte';
  import { api } from './api';
  import { createEditor, type EditorHandle } from './editor';
  import AiPanel from './AiPanel.svelte';
  import { pickProvider, sqlForPrompt } from './aiProvider';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import ExportDialog from './ExportDialog.svelte';
  import { buildFormat, defaultFileName, type ExportChoice } from './exportFormat';
  import ParamsDialog from './ParamsDialog.svelte';
  import { describeFinding } from './risks';
  import DropdownMenu from './DropdownMenu.svelte';
  import type { MenuEntry } from './menu';
  import SearchPathBar from './SearchPathBar.svelte';
  import { loadableSchemas } from './searchPath';
  import { buildSqlSchema } from './sqlSchema';
  import type { QueryTab } from './tabs';
  import type {
    AiProviderInfo,
    AiReply,
    Environment,
    Finding,
    ParamValue,
    QueryOutcome,
  } from './types';
  import { formatSql } from './sqlFormat';
  import { keyLabel, type Keybindings } from './keymap';
  import type { LogEntry } from './queryLog';
  import OutcomeView from './OutcomeView.svelte';
  import ScriptPane from './ScriptPane.svelte';
  import { explainSql, parsePlan, type Plan, type PlanMode } from './planTree';

  interface Props {
    tab: QueryTab;
    active: boolean;
    prefix: string;
    keys: Keybindings;
    environment?: Environment;
    readOnly?: boolean;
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
    onsql,
    onlogged,
  }: Props = $props();

  let host: HTMLDivElement;
  let editor: EditorHandle | undefined;
  let sessionId: string | undefined;
  let sessionPromise: Promise<string> | undefined;
  let searchPath = $state<string[]>([]);
  let allSchemas = $state<string[]>([]);

  let running = $state(false);
  let error = $state('');
  let outcome = $state<QueryOutcome | null>(null);
  let shownSet = $state(0);
  let asking = $state<{ sql: string; names: string[] } | null>(null);
  let lastValues = $state<Record<string, ParamValue>>({});
  // The statement behind the visible result: export runs it again to get every row.
  let lastRun = $state<{ sql: string; values: Record<string, ParamValue> } | null>(null);
  let aiOpen = $state(false);
  let planMode = $state<PlanMode | null>(null);
  let scriptMode = $state(false);
  let scriptActive = $state(false);
  let scriptPane = $state<ScriptPane>();
  let plan = $state<Plan | null>(null);
  let analyzing = $state<{ sql: string; values: Record<string, ParamValue> } | null>(null);
  let aiProviders = $state<AiProviderInfo[]>([]);
  let aiProviderId = $state<string | null>(null);
  let aiBusy = $state(false);
  let aiReply = $state<AiReply | null>(null);
  let aiError = $state('');
  let exporting = $state(false);
  let exported = $state<{ rows: number; path: string } | null>(null);
  let confirming = $state<{
    sql: string;
    values: Record<string, ParamValue>;
    findings: Finding[];
  } | null>(null);

  let current = $derived(outcome?.sets[shownSet]);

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
    if (running || !sql) return;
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

  async function confirmedAnalyze() {
    const pending = analyzing;
    analyzing = null;
    if (pending) await execute(pending.sql, pending.values);
  }

  async function confirmedRun() {
    const pending = confirming;
    confirming = null;
    if (pending) await execute(pending.sql, pending.values);
  }

  async function executeScript(sql: string, values: Record<string, ParamValue>) {
    running = true;
    error = '';
    outcome = null;
    plan = null;
    scriptActive = true;
    await tick();
    try {
      await scriptPane?.run(sql, values);
    } catch (failure) {
      scriptActive = false;
      error = String(failure);
    } finally {
      running = false;
    }
  }

  async function execute(sql: string, values: Record<string, ParamValue>) {
    if (scriptMode) return executeScript(sql, values);
    scriptActive = false;
    running = true;
    error = '';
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
      // Exporting re-executes the statement, so refuse anything that would change data twice.
      if ((await api.checkSql(lastRun.sql)).length > 0) {
        throw t('q.exportRerun');
      }
      const path = await api.pickSavePath(defaultFileName(choice.kind, tab.title), choice.kind);
      if (!path) return;
      const id = await connect();
      const summary = await api.exportQuery(
        id,
        lastRun.sql,
        prefix,
        lastRun.values,
        buildFormat(choice),
        path,
      );
      exported = { rows: summary.rows, path: summary.path };
    } catch (failure) {
      exported = null;
      error = String(failure);
    }
  }

  const AI_PROVIDER_KEY = 'mamutesql.aiProvider';

  async function toggleAi() {
    aiOpen = !aiOpen;
    if (!aiOpen || aiProviders.length > 0) return;
    try {
      aiProviders = await api.aiProviders();
      aiProviderId = pickProvider(aiProviders, localStorage.getItem(AI_PROVIDER_KEY));
    } catch (failure) {
      aiError = String(failure);
    }
  }

  function chooseAiProvider(id: string) {
    aiProviderId = id;
    localStorage.setItem(AI_PROVIDER_KEY, id);
  }

  async function askAi(task: string) {
    if (!aiProviderId) return;
    aiBusy = true;
    aiError = '';
    try {
      const id = await connect();
      const request = {
        provider_id: aiProviderId,
        task,
        current_sql: sqlForPrompt(editor?.text() ?? ''),
        last_error: error || null,
      };
      aiReply = await api.aiAsk(id, request);
    } catch (failure) {
      aiReply = null;
      aiError = String(failure);
    } finally {
      aiBusy = false;
    }
  }

  function cancel() {
    scriptPane?.cancel();
    return sessionId ? api.cancelQuery(sessionId) : Promise.resolve();
  }
</script>

<section class="pane {environment ?? ''}" hidden={!active}>
  {#if aiOpen}
    <AiPanel
      providers={aiProviders}
      providerId={aiProviderId}
      busy={aiBusy}
      reply={aiReply}
      error={aiError}
      onprovider={chooseAiProvider}
      onask={askAi}
      oninsert={(sql) => {
        editor?.setText(sql);
        editor?.focus();
      }}
      onclose={() => (aiOpen = false)}
    />
  {/if}
  <div class="toolbar" role="toolbar">
    <button
      class="primary"
      onclick={requestRun}
      disabled={running}
      title={t('q.hint', { key: keyLabel(keys.run) })}
    >
      {t('q.run')}
    </button>
    <button onclick={cancel} disabled={!running}>{t('q.cancel')}</button>
    <button onclick={formatEditor}>{t('q.format')}</button>
    <button onclick={requestScript} disabled={running}>{t('q.runScript')}</button>
    <DropdownMenu entries={planEntries} ariaLabel={t('q.planAria')} disabled={running}>
      {t('q.plan')} ▾
    </DropdownMenu>
    <button onclick={() => (exporting = true)} disabled={running || !current?.columns.length}>
      {t('q.export')}
    </button>
    <button onclick={toggleAi} aria-pressed={aiOpen}>{t('ai.title')}</button>
    {#if environment && environment !== 'dev'}<span class="badge {environment}">
        {t(`conn.env.${environment}`)}
      </span>{/if}
    {#if readOnly}<span class="badge readonly">{t('q.readOnly')}</span>{/if}
    <span class="spacer"></span>
    <SearchPathBar path={searchPath} schemas={allSchemas} onchange={changeSearchPath} />
    <span class="muted status">
      {#if running}{t('q.running')}{:else if current}
        {outcome?.elapsed_ms} ms · {current.columns.length
          ? t('q.rows', { count: current.rows.length })
          : t('q.affected', { count: current.rows_affected })}
        {#if current.truncated}
          · {t('q.truncated', { count: current.rows.length })}{/if}
        {#if exported}
          · {t('q.exported', exported)}{/if}
      {/if}
    </span>
  </div>
  <div class="editor" bind:this={host}></div>
  {#if scriptActive || error || outcome}
    <div class="results">
      {#if scriptActive}
        <ScriptPane
          bind:this={scriptPane}
          {connect}
          {prefix}
          onfocusstatement={(from, to) => editor?.select(from, to)}
          {onlogged}
        />
      {:else if error}
        <pre class="error">{error}</pre>
      {:else if outcome}
        <OutcomeView {outcome} {plan} {shownSet} onshow={(index) => (shownSet = index)} />
      {/if}
    </div>
  {/if}
</section>

{#if analyzing}
  <ConfirmDialog
    title={t('q.analyzeTitle')}
    lines={[t('q.analyzeLine1'), t('q.analyzeLine2')]}
    confirmLabel={t('q.analyzeConfirm')}
    onconfirm={confirmedAnalyze}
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
    onconfirm={confirmedRun}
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
  .badge {
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    text-transform: uppercase;
    font-size: 11px;
  }
  .badge.prod {
    color: var(--env-prod);
    border-color: var(--env-prod);
  }
  .badge.staging {
    color: var(--env-staging);
    border-color: var(--env-staging);
  }
  .badge.readonly {
    color: var(--text-muted);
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
  .status {
    font-size: var(--size-small);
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
