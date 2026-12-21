<script lang="ts">
  import type { AppUpdate } from './appUpdate.svelte';
  import { ABOUT_INFO } from './aboutInfo';
  import { t } from './i18n/index.svelte';

  interface Props {
    update: AppUpdate;
    onclose: () => void;
  }
  let { update, onclose }: Props = $props();

  let copied = $state(false);
  let installing = $derived(update.status === 'installing');

  // The webview must never navigate away from the app, so the link is copied.
  async function copy(url: string) {
    await navigator.clipboard.writeText(url);
    copied = true;
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('update.title')}>
  <div class="dialog">
    <h2>{t('update.title')}</h2>
    {#if update.status === 'checking'}
      <p>{t('update.checking')}</p>
    {:else if update.status === 'current'}
      <p>{t('update.current', { version: ABOUT_INFO.version })}</p>
    {:else if update.info}
      <p>{t('update.available', { version: update.info.version })}</p>
      {#if update.info.notes}<pre>{update.info.notes}</pre>{/if}
      {#if !update.info.canInstall}
        <p>{t('update.manual')}</p>
        <code>{update.info.url}</code>
      {/if}
    {/if}
    {#if installing}
      <progress value={update.progress ?? undefined} max="1"></progress>
      <p class="muted">{t('update.installing')}</p>
    {/if}
    {#if update.status === 'failed'}
      <p class="failure">{t('update.failed', { error: update.error })}</p>
    {/if}
    <div class="row">
      <button onclick={onclose} disabled={installing}>{t('update.close')}</button>
      {#if update.info?.canInstall && update.status !== 'current'}
        <button class="primary" onclick={() => update.install()} disabled={installing}>
          {t('update.install')}
        </button>
      {:else if update.info && !update.info.canInstall}
        <button class="primary" onclick={() => copy(update.info?.url ?? '')}>
          {copied ? t('tw.copied') : t('about.copy')}
        </button>
      {/if}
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
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: min(560px, 94vw);
    max-height: 85vh;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: var(--size-base);
  }
  p {
    margin: 0;
  }
  pre {
    margin: 0;
    overflow: auto;
    min-height: 0;
    white-space: pre-wrap;
    font-family: inherit;
    font-size: var(--size-small);
    user-select: text;
  }
  code {
    user-select: text;
    overflow-wrap: anywhere;
  }
  progress {
    width: 100%;
    accent-color: var(--cor-acao);
  }
  .failure {
    color: var(--cor-erro);
  }
  .row {
    display: flex;
    gap: var(--space-3);
    justify-content: flex-end;
  }
</style>
