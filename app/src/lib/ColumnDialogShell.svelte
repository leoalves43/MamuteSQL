<script lang="ts">
  import type { Snippet } from 'svelte';
  import { t } from './i18n/index.svelte';

  interface Props {
    title: string;
    runLabel: string;
    canRun: boolean;
    busy: boolean;
    error: string;
    danger?: boolean;
    onrun: () => void;
    oncancel: () => void;
    children: Snippet;
  }
  let {
    title,
    runLabel,
    canRun,
    busy,
    error,
    danger = false,
    onrun,
    oncancel,
    children,
  }: Props = $props();
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={title}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      onrun();
    }}
  >
    <h2>{title}</h2>
    {@render children()}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="row">
      <button type="button" onclick={oncancel} disabled={busy}>{t('common.cancel')}</button>
      <button class={danger ? 'danger' : 'primary'} type="submit" disabled={!canRun}>
        {runLabel}
      </button>
    </div>
  </form>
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
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: 480px;
    max-width: 90vw;
    max-height: 85vh;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: var(--size-base);
  }
  .dialog :global(p) {
    margin: 0;
  }
  .dialog :global(label) {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-muted);
  }
  .dialog :global(pre) {
    margin: 0;
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    font-family: var(--font-code);
    font-size: var(--size-small);
    white-space: pre-wrap;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    justify-content: flex-end;
  }
  .dialog .error {
    color: var(--danger);
    white-space: pre-wrap;
  }
</style>
