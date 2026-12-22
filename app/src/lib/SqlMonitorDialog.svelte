<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import type { MessageKey } from './i18n/en';
  import { asText, SqlMonitorView } from './sqlMonitor.svelte';
  import type { SqlEntry, SqlOrigin } from './types';

  interface Props {
    /** Opens `sql` in a new editor tab of the connection it ran on (never runs it). */
    onopen: (connection: string, sql: string) => void;
    onclose: () => void;
  }
  let { onopen, onclose }: Props = $props();

  const view = untrack(
    () =>
      new SqlMonitorView({
        start: (onEntry) => api.monitorStart(onEntry),
        stop: () => api.monitorStop(),
      }),
  );
  const ORIGINS: SqlOrigin[] = [
    'editor',
    'grid',
    'navigator',
    'script',
    'import',
    'copy',
    'instance',
    'other',
  ];

  let list = $state<HTMLDivElement>();
  let following = true;

  onMount(() => void view.open());
  onDestroy(() => void view.close());

  // Follows the newest command unless the owner scrolled up to read.
  $effect(() => {
    void view.visible.length;
    if (following && list) list.scrollTop = list.scrollHeight;
  });

  const onScroll = () => {
    if (!list) return;
    following = list.scrollTop + list.clientHeight >= list.scrollHeight - 8;
  };
  const oneLine = (sql: string) => sql.replace(/\s+/g, ' ').trim();
  const clock = (entry: SqlEntry) => new Date(entry.at_ms).toLocaleTimeString();
  const copy = (text: string) => void navigator.clipboard.writeText(text);
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('mon.title')}>
  <div class="dialog">
    <h2>{t('mon.title')}</h2>
    <p class="muted">{t('mon.hint')}</p>
    <div class="bar">
      <input
        type="search"
        placeholder={t('mon.find')}
        aria-label={t('mon.findAria')}
        bind:value={view.filter.text}
      />
      <select bind:value={view.filter.connection} aria-label={t('mon.allConnections')}>
        <option value="">{t('mon.allConnections')}</option>
        {#each view.connections as name (name)}<option value={name}>{name}</option>{/each}
      </select>
      <select bind:value={view.filter.origin} aria-label={t('mon.allOrigins')}>
        <option value="">{t('mon.allOrigins')}</option>
        {#each ORIGINS as origin (origin)}
          <option value={origin}>{t(`mon.origin.${origin}` as MessageKey)}</option>
        {/each}
      </select>
      <label class="check">
        <input type="checkbox" bind:checked={view.filter.onlyErrors} />{t('mon.onlyErrors')}
      </label>
    </div>
    <div class="bar">
      <button onclick={() => view.togglePause()}>
        {view.paused ? t('mon.resume') : t('mon.pause')}
      </button>
      <button onclick={() => view.clear()}>{t('mon.clear')}</button>
      <button onclick={() => copy(asText(view.visible))}>{t('mon.copyShown')}</button>
      <span class="muted">
        {t('mon.shown', { shown: view.visible.length, total: view.entries.length })}
      </span>
    </div>
    {#if view.paused}<p class="muted">{t('mon.paused')}</p>{/if}
    {#if view.error}<p class="error" role="alert">{view.error}</p>{/if}
    <div class="list" bind:this={list} onscroll={onScroll}>
      {#each view.visible as entry (entry.id)}
        <div class="entry" class:failed={entry.error !== null}>
          <button class="line" onclick={() => view.toggleExpanded(entry.id)}>
            <span class="time">{clock(entry)}</span>
            <span class="origin">{t(`mon.origin.${entry.origin}` as MessageKey)}</span>
            <span class="took" class:slow={entry.slow}>
              {t('mon.ms', { ms: entry.duration_ms })}{entry.slow ? ` · ${t('mon.slow')}` : ''}
            </span>
            <span class="rows">
              {entry.rows === null ? '' : t('mon.rows', { count: entry.rows })}
            </span>
            <span class="sql">{oneLine(entry.sql)}</span>
          </button>
          {#if view.expanded === entry.id}
            <div class="full">
              <p class="muted">{entry.connection}</p>
              <pre>{entry.sql}</pre>
              {#if entry.error}<pre class="error">{entry.error}</pre>{/if}
              <div class="bar">
                <button class="compact" onclick={() => copy(entry.sql)}>{t('mon.copy')}</button>
                <button
                  class="compact"
                  onclick={() => {
                    onopen(entry.connection, entry.sql);
                    onclose();
                  }}
                >
                  {t('mon.openEditor')}
                </button>
              </div>
            </div>
          {/if}
        </div>
      {:else}
        <p class="muted">{t('mon.empty')}</p>
      {/each}
    </div>
    <div class="bar end"><button onclick={onclose}>{t('common.close')}</button></div>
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
    padding: var(--space-4);
    width: min(1100px, 95vw);
    height: min(720px, 90vh);
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2,
  p {
    margin: 0;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .bar input[type='search'] {
    flex: 2 1 14em;
    min-width: 14em;
  }
  .bar select {
    flex: 1 1 10em;
    min-width: 0;
  }
  .end {
    justify-content: flex-end;
  }
  .check {
    white-space: nowrap;
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .list {
    flex: 1 1 0;
    min-height: 0;
    overflow: auto;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    font-family: var(--font-code);
    font-size: var(--size-small);
  }
  .entry {
    border-bottom: 1px solid var(--border-subtle);
  }
  .entry.failed {
    border-left: 3px solid var(--danger);
  }
  .line {
    display: flex;
    gap: var(--space-3);
    width: 100%;
    border: 0;
    background: none;
    text-align: left;
    min-height: var(--row-height);
    align-items: center;
  }
  .time,
  .origin,
  .took,
  .rows {
    flex: 0 0 auto;
    color: var(--text-muted);
  }
  .took.slow {
    color: var(--danger);
  }
  .sql {
    flex: 1 1 0;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .full {
    padding: var(--space-2) var(--space-3);
    background: var(--bg-hover);
  }
  pre {
    margin: 0;
    white-space: pre-wrap;
    user-select: text;
  }
  .muted {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
