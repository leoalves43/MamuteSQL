<script lang="ts">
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

<section class="ai" aria-label="AI assistant">
  <div class="row">
    <strong>Ask AI</strong>
    <select
      aria-label="Provider"
      value={providerId ?? ''}
      onchange={(event) => onprovider(event.currentTarget.value)}
    >
      {#each providers as provider}
        <option value={provider.id} disabled={!provider.available}>
          {provider.label}{provider.available ? '' : ' (not installed)'}
        </option>
      {/each}
    </select>
    <span class="muted">Only table and column names are sent, never rows.</span>
    <button class="close" onclick={onclose} aria-label="Close assistant">×</button>
  </div>
  <form
    class="row"
    onsubmit={(event) => {
      event.preventDefault();
      if (task.trim() && providerId) onask(task);
    }}
  >
    <input bind:value={task} placeholder="Describe the query, or ask to fix the error…" />
    <button class="primary" type="submit" disabled={busy || !providerId || !task.trim()}>
      {busy ? 'Asking…' : 'Ask'}
    </button>
  </form>
  {#if !providerId}<p class="error">
      No AI CLI found. Install Claude Code or Codex and log in.
    </p>{/if}
  {#if error}<p class="error">{error}</p>{/if}
  {#if reply}
    <pre class="answer">{reply.text}</pre>
    {#if reply.sql}
      <button onclick={() => reply?.sql && oninsert(reply.sql)}>Insert into editor</button>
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
