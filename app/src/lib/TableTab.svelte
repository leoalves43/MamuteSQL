<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import TableData from './TableData.svelte';
  import TableFields from './TableFields.svelte';
  import TableConstraints from './TableConstraints.svelte';
  import ColumnActions from './ColumnActions.svelte';
  import TableTriggers from './TableTriggers.svelte';
  import type { QueryTab } from './tabs';
  import type { UnsavedChanges } from './unsavedChanges.svelte';
  import type { ColumnRequest, Environment, TableField } from './types';

  interface Props {
    tab: QueryTab;
    table: { schema: string; name: string; condition?: string };
    environment: Environment | undefined;
    readOnly: boolean;
    active: boolean;
    unsaved: UnsavedChanges;
    onopentable: (schema: string, name: string, condition?: string) => void;
  }
  let { tab, table, environment, readOnly, active, unsaved, onopentable }: Props = $props();
  const { schema, name } = untrack(() => table);

  type View = 'fields' | 'constraints' | 'ddl' | 'data' | 'triggers';
  const VIEWS: View[] = ['fields', 'constraints', 'ddl', 'data', 'triggers'];
  const LABELS: Record<View, () => string> = {
    fields: () => t('tw.fields'),
    constraints: () => t('tw.constraints'),
    ddl: () => t('tw.ddl'),
    data: () => t('tw.data'),
    triggers: () => t('tw.triggers'),
  };

  // A window opened on one row (master-detail) goes straight to the data it was opened for.
  let view = $state<View>(untrack(() => (table.condition ? 'data' : 'fields')));
  /** Data is mounted on first visit and kept, so filter and pending edits survive switching. */
  let dataOpened = $state(untrack(() => !!table.condition));
  let fields = $state.raw<TableField[] | null>(null);
  let fieldsError = $state('');
  let ddl = $state<string | null>(null);
  let ddlError = $state('');
  let copied = $state(false);
  let comment = $state('');
  let columnRequest = $state<ColumnRequest | null>(null);

  let sessionPromise: Promise<string> | undefined;
  let fieldsPromise: Promise<TableField[]> | undefined;

  // Failures are forgotten, so the next try asks the server again.
  function session(): Promise<string> {
    sessionPromise ??= api.openSession(tab.serverId, tab.database).catch((failure) => {
      sessionPromise = undefined;
      throw failure;
    });
    return sessionPromise;
  }

  function loadFields(): Promise<TableField[]> {
    fieldsPromise ??= session()
      .then((id) => api.tableFields(id, schema, name))
      .catch((failure) => {
        fieldsPromise = undefined;
        throw failure;
      });
    return fieldsPromise;
  }

  async function keyColumns(): Promise<string[]> {
    return (await loadFields())
      .filter((field) => field.key_position !== null)
      .sort((a, b) => (a.key_position ?? 0) - (b.key_position ?? 0))
      .map((field) => field.name);
  }

  async function show(next: View) {
    view = next;
    if (next === 'data') dataOpened = true;
    if (next !== 'ddl' || ddl !== null) return;
    ddlError = '';
    try {
      ddl = (await api.objectDdl(await session(), schema, name, 'table')).sql;
    } catch (failure) {
      ddlError = String(failure);
    }
  }

  /** The DDL lists the triggers, so it is read again next time. */
  function forgetDdl() {
    ddl = null;
    copied = false;
  }

  async function copy() {
    await navigator.clipboard.writeText(ddl ?? '');
    copied = true;
  }

  function readFields() {
    loadFields().then(
      (loaded) => (fields = loaded),
      (failure) => (fieldsError = String(failure)),
    );
  }

  function columnChanged() {
    columnRequest = null;
    fieldsPromise = undefined;
    forgetDdl();
    readFields();
  }

  readFields();
  // The header shows it; a failure here must not hide the fields.
  void session()
    .then((id) => api.tableComment(id, schema, name))
    .then(
      (text) => (comment = text ?? ''),
      () => {},
    );

  onDestroy(() => {
    void sessionPromise?.then((id) => api.closeSession(id));
  });
</script>

<section class="pane {environment ?? ''}" hidden={!active}>
  <header>
    <strong>{schema}.{name}</strong>
    <div role="tablist">
      {#each VIEWS as item (item)}
        <button role="tab" aria-selected={view === item} onclick={() => show(item)}>
          {LABELS[item]()}
        </button>
      {/each}
    </div>
    {#if readOnly}<span class="muted">{t('q.readOnly')}</span>{/if}
  </header>
  {#if comment}<p class="comment muted">{comment}</p>{/if}

  {#if view === 'fields'}
    {#if fieldsError}<pre class="failure">{fieldsError}</pre>
    {:else if fields}
      <TableFields {fields} {readOnly} oncolumn={(request) => (columnRequest = request)} />
    {:else}<p class="muted">{t('tw.loading')}</p>{/if}
  {:else if view === 'constraints'}
    <TableConstraints {schema} table={name} {session} />
  {:else if view === 'ddl'}
    {#if ddlError}<pre class="failure">{ddlError}</pre>
    {:else if ddl !== null}
      <div>
        <button class="compact" onclick={copy}>{copied ? t('tw.copied') : t('tw.copy')}</button>
      </div>
      <pre class="ddl">{ddl}</pre>
    {:else}<p class="muted">{t('tw.loading')}</p>{/if}
  {:else if view === 'triggers'}
    <TableTriggers
      serverId={tab.serverId}
      database={tab.database}
      {schema}
      table={name}
      {session}
      {readOnly}
      production={environment === 'prod'}
      onchanged={forgetDdl}
    />
  {/if}
  {#if dataOpened}
    <div class="data" hidden={view !== 'data'}>
      <TableData
        serverId={tab.serverId}
        database={tab.database}
        {schema}
        table={name}
        {session}
        key={keyColumns}
        tabId={tab.id}
        {unsaved}
        {onopentable}
        initialCondition={table.condition}
      />
    </div>
  {/if}
</section>

{#if columnRequest}
  <ColumnActions
    request={columnRequest}
    serverId={tab.serverId}
    database={tab.database}
    {schema}
    table={name}
    {session}
    production={environment === 'prod'}
    ondone={columnChanged}
    onclose={() => (columnRequest = null)}
    onfailure={(message) => {
      columnRequest = null;
      fieldsError = message;
    }}
  />
{/if}

<style>
  .pane {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }
  .pane[hidden],
  .data[hidden] {
    display: none;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-1) var(--space-3);
    border-bottom: 1px solid var(--border-subtle);
  }
  [role='tab'] {
    border: 0;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    background: none;
  }
  [role='tab'][aria-selected='true'] {
    border-bottom-color: var(--accent-primary);
  }
  .comment {
    margin: 0;
    padding: var(--space-1) var(--space-3);
    white-space: pre-wrap;
    user-select: text;
  }
  .data {
    display: flex;
    flex-direction: column;
    flex: 1 1 0;
    min-height: 0;
  }
  .ddl {
    flex: 1 1 0;
    min-height: 0;
    overflow: auto;
    margin: 0;
    padding: var(--space-3);
    font-family: var(--font-code);
    font-size: var(--size-small);
    user-select: text;
  }
  .failure {
    margin: 0;
    padding: var(--space-3);
    color: var(--cor-erro);
    white-space: pre-wrap;
  }
</style>
