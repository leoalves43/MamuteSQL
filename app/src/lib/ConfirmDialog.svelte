<script lang="ts">
  import { t } from './i18n/index.svelte';
  interface Props {
    title: string;
    lines: string[];
    confirmLabel: string;
    onconfirm: () => void;
    oncancel: () => void;
  }
  let { title, lines, confirmLabel, onconfirm, oncancel }: Props = $props();
</script>

<div class="overlay" role="alertdialog" aria-modal="true" aria-label={title}>
  <div class="dialog">
    <h2>{title}</h2>
    {#each lines as line}<p>{line}</p>{/each}
    <div class="row">
      <button onclick={oncancel}>{t('common.cancel')}</button>
      <button class="danger" onclick={onconfirm}>{confirmLabel}</button>
    </div>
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
    background: var(--bg-raised);
    border: 1px solid var(--danger);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: 460px;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: 15px;
    color: var(--danger);
  }
  p {
    margin: 0;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    justify-content: flex-end;
  }
</style>
