<script lang="ts">
  import type { CellEdits } from './cellEdits.svelte';
  import { t } from './i18n/index.svelte';

  interface Props {
    edits: CellEdits;
  }
  let { edits }: Props = $props();
</script>

{#if edits.message}<span class="note" title={edits.message}>{edits.message}</span>{/if}
{#if edits.inserted > 0}
  <span class="note" title={t('row.inserted', { count: edits.inserted })}>
    {t('row.inserted', { count: edits.inserted })}
  </span>
{/if}
{#if edits.count > 0}
  <span class="muted">{t('edit.count', { count: edits.count })}</span>
  <button class="compact" onclick={() => edits.discard()} disabled={edits.saving}>
    {t('edit.discard')}
  </button>
  <button class="compact primary" onclick={() => edits.review()} disabled={edits.saving}>
    {t('common.save')}…
  </button>
{/if}

{#if edits.statements}
  <div class="overlay" role="alertdialog" aria-modal="true" aria-label={t('edit.title')}>
    <div class="dialog">
      <h2>{t('edit.title')}</h2>
      <p>{t('edit.note')}</p>
      {#if edits.removed.size > 0}
        <p class="warning">{t('row.deleteWarning', { count: edits.removed.size })}</p>
      {/if}
      <pre>{edits.statements.map((statement) => `${statement};`).join('\n\n')}</pre>
      <div class="row">
        <button onclick={() => (edits.statements = null)}>{t('common.cancel')}</button>
        <button class="danger" onclick={() => edits.confirm()}>{t('edit.run')}</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .note {
    max-width: 22rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--cor-atencao);
  }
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
    border: 1px solid var(--danger);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: min(760px, 94vw);
    max-height: 85vh;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: var(--size-base);
    color: var(--danger);
  }
  p {
    margin: 0;
  }
  .warning {
    color: var(--danger);
  }
  pre {
    margin: 0;
    overflow: auto;
    min-height: 0;
    white-space: pre-wrap;
    font-family: var(--font-code);
    font-size: var(--size-small);
  }
  .row {
    display: flex;
    gap: var(--space-3);
    justify-content: flex-end;
  }
</style>
