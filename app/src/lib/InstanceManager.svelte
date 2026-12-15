<script lang="ts">
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import type { BackendActivity, PreparedTransaction } from './types';

  interface Props {
    connect: () => Promise<string>;
    readOnly: boolean;
    onscript: (title: string, sql: string) => void;
    onclose: () => void;
  }
  let { connect, readOnly, onscript, onclose }: Props = $props();

  const AUTO_REFRESH_MS = 5000;

  let sessions = $state<BackendActivity[]>([]);
  let prepared = $state<PreparedTransaction[]>([]);
  let auto = $state(false);
  let loaded = $state(false);
  let pending = $state<{ pid: number; terminate: boolean } | null>(null);
  let error = $state('');

  async function refresh() {
    try {
      const id = await connect();
      sessions = await api.listActivity(id);
      prepared = await api.listPreparedTransactions(id);
      loaded = true;
      error = '';
    } catch (failure) {
      error = String(failure);
    }
  }

  $effect(() => {
    void refresh();
    if (!auto) return;
    const timer = setInterval(() => void refresh(), AUTO_REFRESH_MS);
    return () => clearInterval(timer);
  });

  async function confirmSignal() {
    const request = pending;
    pending = null;
    if (!request) return;
    try {
      const signalled = await api.signalBackend(await connect(), request.pid, request.terminate);
      error = signalled ? '' : t('in.signalMissed', { pid: request.pid });
    } catch (failure) {
      error = String(failure);
    }
    await refresh();
  }

  async function showPrepared(gid: string, commit: boolean) {
    try {
      const script = await api.preparedScript(gid, commit);
      onscript(t('in.tabPrepared', { gid }), script.sql);
    } catch (failure) {
      error = String(failure);
    }
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('in.aria')}>
  <div class="dialog">
    <h2>{t('in.title')}</h2>
    <div class="row">
      <button onclick={refresh}>{t('in.refresh')}</button>
      <label class="check"><input type="checkbox" bind:checked={auto} /> {t('in.auto')}</label>
      <span class="grow"></span>
      <button onclick={onclose}>{t('common.close')}</button>
    </div>
    {#if error}<p class="error">{error}</p>{/if}
    {#if pending}
      <div class="row confirm">
        <span class="error">
          {pending.terminate
            ? t('in.confirmTerminate', { pid: pending.pid })
            : t('in.confirmCancel', { pid: pending.pid })}
        </span>
        <button onclick={() => (pending = null)}>{t('common.cancel')}</button>
        <button class="primary" onclick={confirmSignal}>{t('in.confirm')}</button>
      </div>
    {/if}
    <h3>{t('in.sessions')}</h3>
    {#if loaded && sessions.length === 0}<p class="muted">{t('in.noSessions')}</p>{/if}
    <ul>
      {#each sessions as session (session.pid)}
        <li class:blocked={session.blocked_by.length > 0}>
          <div class="head">
            <strong>{session.pid}</strong>
            <span>{session.user ?? ''}@{session.database ?? ''}</span>
            <span class="muted">{session.state ?? t('in.idle')}</span>
            {#if session.query_seconds !== null}
              <span class="muted">
                {t('in.seconds', { seconds: Math.round(session.query_seconds) })}
              </span>
            {/if}
            {#if session.blocked_by.length > 0}
              <span class="error">
                {t('in.blockedBy', { pids: session.blocked_by.join(', ') })}
              </span>
            {/if}
            <span class="grow"></span>
            <button
              disabled={readOnly}
              title={readOnly ? t('in.readOnly') : ''}
              onclick={() => (pending = { pid: session.pid, terminate: false })}
            >
              {t('in.cancel')}
            </button>
            <button
              disabled={readOnly}
              title={readOnly ? t('in.readOnly') : ''}
              onclick={() => (pending = { pid: session.pid, terminate: true })}
            >
              {t('in.terminate')}
            </button>
          </div>
          <code>{session.query}</code>
        </li>
      {/each}
    </ul>
    <h3>{t('in.prepared')}</h3>
    {#if loaded && prepared.length === 0}<p class="muted">{t('in.noPrepared')}</p>{/if}
    <ul>
      {#each prepared as item (item.gid)}
        <li class="head">
          <strong>{item.gid}</strong>
          <span class="muted">{item.owner}@{item.database} · {item.prepared_at}</span>
          <span class="grow"></span>
          <button onclick={() => showPrepared(item.gid, true)}>{t('in.commit')}</button>
          <button onclick={() => showPrepared(item.gid, false)}>{t('in.rollback')}</button>
        </li>
      {/each}
    </ul>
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
    width: min(860px, 94vw);
    max-height: 88vh;
    overflow: auto;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2,
  h3 {
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    padding: var(--space-1) 0;
    border-bottom: 1px solid var(--border-subtle);
  }
  li.blocked {
    border-left: 3px solid var(--danger);
    padding-left: var(--space-2);
  }
  .row,
  .head {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .grow {
    flex: 1;
  }
  code {
    display: block;
    color: var(--text-muted);
    font-family: var(--font-code);
    white-space: pre-wrap;
    max-height: 4.5em;
    overflow: hidden;
  }
  .muted {
    color: var(--text-muted);
    margin: 0;
  }
  .error {
    color: var(--danger);
  }
</style>
