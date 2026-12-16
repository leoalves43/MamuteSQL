<script lang="ts">
  import logoUrl from '../../assets/logo.svg';
  import { ABOUT_INFO } from './aboutInfo';
  import { t } from './i18n/index.svelte';

  interface Props {
    onclose: () => void;
  }
  let { onclose }: Props = $props();

  let copiedUrl = $state('');

  // The webview must never navigate away from the app, so links are copied instead of followed.
  async function copyLink(url: string) {
    await navigator.clipboard.writeText(url);
    copiedUrl = url;
  }
</script>

<svelte:window onkeydown={(event) => event.key === 'Escape' && onclose()} />

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('about.title')}>
  <div class="dialog">
    <img src={logoUrl} alt="" width="96" height="96" />
    <h2>{ABOUT_INFO.name}</h2>
    <p class="muted">{t('about.version', { version: ABOUT_INFO.version })}</p>
    <p>{t('splash.tagline')}</p>
    <dl>
      <dt>{t('about.developer')}</dt>
      <dd>{ABOUT_INFO.developerNick}</dd>
      <dt>{t('about.repository')}</dt>
      <dd>
        <code>{ABOUT_INFO.repositoryUrl}</code>
        <button onclick={() => copyLink(ABOUT_INFO.repositoryUrl)}>{t('about.copy')}</button>
      </dd>
      <dt>{t('about.license')}</dt>
      <dd>
        {ABOUT_INFO.licenseName}
        <button onclick={() => copyLink(ABOUT_INFO.licenseUrl)}>{t('about.copy')}</button>
      </dd>
    </dl>
    <p class="muted small">{t('about.notice')}</p>
    {#if copiedUrl}<p class="ok small">{t('about.copied', { url: copiedUrl })}</p>{/if}
    <div class="row">
      <button class="primary" onclick={onclose}>{t('common.close')}</button>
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
    width: 560px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
    text-align: center;
  }
  h2 {
    margin: 0;
    font-size: 20px;
  }
  p {
    margin: 0;
  }
  .small {
    font-size: var(--size-small);
  }
  .ok {
    color: var(--cor-sucesso);
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--space-2) var(--space-4);
    margin: var(--space-3) 0;
    text-align: left;
    align-self: stretch;
  }
  dt {
    color: var(--text-muted);
  }
  dd {
    margin: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  code {
    font-family: var(--font-code);
    overflow-wrap: anywhere;
  }
  .row {
    align-self: flex-end;
    margin-top: var(--space-3);
  }
</style>
