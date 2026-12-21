<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import TriggerDialog from './TriggerDialog.svelte';
  import { newTriggerSql, TriggerForm, type TriggerAction } from './triggerChange.svelte';
  import type { TriggerChange, TriggerInfo } from './types';

  interface Props {
    serverId: string;
    database: string;
    schema: string;
    table: string;
    session: () => Promise<string>;
    readOnly: boolean;
    production: boolean;
    /** A trigger changed, so the table's DDL is stale. */
    onchanged: () => void;
  }
  let { serverId, database, schema, table, session, readOnly, production, onchanged }: Props =
    $props();

  let triggers = $state.raw<TriggerInfo[] | null>(null);
  let selected = $state('');
  let error = $state('');
  let form = $state<TriggerForm | null>(null);
  const current = $derived(triggers?.find((trigger) => trigger.name === selected));

  const backend = {
    script: (change: TriggerChange) => api.triggerChangeScript(schema, table, change),
    apply: (change: TriggerChange) =>
      api.applyTriggerChange(serverId, database, schema, table, change),
  };

  async function load() {
    try {
      triggers = await api.tableTriggers(await session(), schema, table);
      error = '';
    } catch (failure) {
      error = String(failure);
    }
  }

  function create() {
    const sql = newTriggerSql(schema, table);
    form = new TriggerForm(backend, 'create', '', sql, production);
  }

  function change(action: Exclude<TriggerAction, 'create'>) {
    if (current) form = TriggerForm.forTrigger(backend, action, current, production);
  }

  async function done() {
    form = null;
    onchanged();
    await load();
  }

  onMount(() => void load());
</script>

<div class="bar">
  <button class="compact" onclick={create} disabled={readOnly}>{t('tg.new')}</button>
  <button class="compact" onclick={() => change('replace')} disabled={readOnly || !current}>
    {t('tg.edit')}
  </button>
  <button
    class="compact"
    onclick={() => change(current?.enabled ? 'disable' : 'enable')}
    disabled={readOnly || !current}
  >
    {current && !current.enabled ? t('tg.enable') : t('tg.disable')}
  </button>
  <button class="compact" onclick={() => change('drop')} disabled={readOnly || !current}>
    {t('tg.drop')}
  </button>
</div>
{#if error}<pre class="failure">{error}</pre>
{:else if !triggers}<p class="muted">{t('tw.loading')}</p>
{:else if triggers.length === 0}<p class="muted">{t('tg.none')}</p>
{:else}
  <div class="scroll">
    <table>
      <thead>
        <tr>
          <th>{t('tw.name')}</th>
          <th>{t('tg.timing')}</th>
          <th>{t('tg.events')}</th>
          <th>{t('tg.function')}</th>
          <th>{t('tg.enabled')}</th>
        </tr>
      </thead>
      <tbody>
        {#each triggers as trigger (trigger.name)}
          <tr class:selected={trigger.name === selected}>
            <td>
              <button onclick={() => (selected = trigger.name)}>{trigger.name}</button>
            </td>
            <td>{trigger.timing}</td>
            <td>{trigger.events}</td>
            <td>{trigger.function}</td>
            <td>{trigger.enabled ? t('tw.yes') : t('tw.no')}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  {#if current}<pre class="definition">{current.definition};</pre>{/if}
{/if}

{#if form}
  <TriggerDialog {form} ondone={done} oncancel={() => (form = null)} />
{/if}

<style>
  .bar {
    display: flex;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
  }
  p {
    padding: 0 var(--space-3);
  }
  .scroll {
    overflow: auto;
    min-height: 0;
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
  }
  th {
    color: var(--text-muted);
  }
  tr.selected {
    background: var(--cor-destaque-fundo);
  }
  td button {
    border: 0;
    background: none;
    padding: 0;
    font: inherit;
  }
  .definition,
  .failure {
    margin: 0;
    padding: var(--space-3);
    white-space: pre-wrap;
    font-family: var(--font-code);
    font-size: var(--size-small);
    user-select: text;
    overflow: auto;
  }
  .failure {
    color: var(--cor-erro);
  }
</style>
