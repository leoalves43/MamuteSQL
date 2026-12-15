<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { AiProviderInfo, AiReply } from './types';

  interface Props {
    providers: AiProviderInfo[];
    providerId: string | null;
    busy: boolean;
    reply: AiReply | null;
    error: string;
    onprovider: (id: string) => void;
    onask: (task: string) => void;
    oninsert: (sql: string) => void;
    onclose: () => void;
  }
  let { providers, providerId, busy, reply, error, onprovider, onask, oninsert, onclose }: Props =
    $props();
  let task = $state('');
</script>

<section class="ai" aria-label={t('ai.aria')}>
  <div class="row">
    <strong>{t('ai.title')}</strong>
    <select
      aria-label={t('ai.provider')}
      value={providerId ?? ''}
      onchange={(event) => onprovider(event.currentTarget.value)}
    >
      {#each providers as provider}
        <option value={provider.id} disabled={!provider.available}>
          {provider.label}{provider.available ? '' : ` ${t('ai.notInstalled')}`}
        </option>
      {/each}
    </select>
    <span class="muted">{t('ai.privacy')}</span>
    <button class="close" onclick={onclose} aria-label={t('ai.closeAria')}>×</button>
  </div>
  <form
    class="row"
    onsubmit={(event) => {
      event.preventDefault();
      if (task.trim() && providerId) onask(task);
    }}
  >
    <input bind:value={task} placeholder={t('ai.placeholder')} />
    <button class="primary" type="submit" disabled={busy || !providerId || !task.trim()}>
      {busy ? t('ai.asking') : t('ai.ask')}
    </button>
  </form>
  {#if !providerId}<p class="error">
      {t('ai.none')}
    </p>{/if}
  {#if error}<p class="error">{error}</p>{/if}
  {#if reply}
    <pre class="answer">{reply.text}</pre>
    {#if reply.sql}
      <button onclick={() => reply?.sql && oninsert(reply.sql)}>{t('ai.insert')}</button>
    {/if}
  {/if}
</section>

<style>
  .ai {
    border-bottom: 1px solid var(--border-subtle);
    background: var(--bg-raised);
    padding: var(--space-3);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .row {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }
  form.row input {
    flex: 1;
  }
  .close {
    margin-left: auto;
    border: 0;
    background: none;
  }
  .answer {
    margin: 0;
    max-height: 160px;
    overflow: auto;
    white-space: pre-wrap;
    color: var(--text-primary);
  }
  .error {
    color: var(--danger);
    margin: 0;
  }
  p {
    margin: 0;
  }
</style>
