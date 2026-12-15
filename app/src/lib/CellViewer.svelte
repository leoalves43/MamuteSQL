<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { buildViews, type ViewMode } from './cellViews';

  interface Props {
    column: string;
    row: number;
    value: string | null;
    onclose: () => void;
  }
  let { column, row, value, onclose }: Props = $props();

  const views = $derived(value === null ? null : buildViews(value));
  let chosen = $state<ViewMode | null>(null);
  const mode = $derived(
    chosen && views?.modes.includes(chosen) ? chosen : (views?.modes[0] ?? null),
  );
  let copied = $state(false);

  const shownText = $derived.by(() => {
    if (!views) return '';
    if (mode === 'json') return views.json ?? '';
    if (mode === 'xml') return views.xml ?? '';
    return mode === 'hex' ? (views.hex ?? '') : views.text;
  });

  async function copy() {
    await navigator.clipboard.writeText(shownText);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('cv.aria')}>
  <div class="dialog">
    <h2>{t('cv.title', { column, row })}</h2>
    {#if views}
      <div class="row">
        {#each views.modes as option (option)}
          <button class:active={mode === option} onclick={() => (chosen = option)}>
            {t(`cv.${option}`)}
          </button>
        {/each}
        {#if views.byteCount !== null}<span class="muted">
            {t('cv.size', { count: views.byteCount })}
          </span>{/if}
        <span class="grow"></span>
        {#if mode !== 'image' && mode}
          <button onclick={copy}>{copied ? t('cv.copied') : t('cv.copy')}</button>
        {/if}
        <button onclick={onclose}>{t('common.close')}</button>
      </div>
      {#if mode === 'image' && views.imageUrl}
        <img src={views.imageUrl} alt={t('cv.title', { column, row })} />
      {:else if mode}
        <pre>{shownText}</pre>
      {:else if views.kind === 'pdf'}
        <p class="muted">{t('cv.pdf')}</p>
      {:else}
        <p class="muted">{t('cv.binary')}</p>
      {/if}
    {:else}
      <p class="muted">{t('cv.null')}</p>
      <div class="row"><button onclick={onclose}>{t('common.close')}</button></div>
    {/if}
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
    width: min(820px, 94vw);
    max-height: 88vh;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2 {
    margin: 0;
  }
  .row {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .grow {
    flex: 1;
  }
  .active {
    color: var(--accent-primary);
  }
  pre {
    margin: 0;
    overflow: auto;
    font-family: var(--font-code);
    white-space: pre-wrap;
    word-break: break-all;
  }
  img {
    max-width: 100%;
    max-height: 60vh;
    object-fit: contain;
    align-self: center;
  }
  .muted {
    color: var(--text-muted);
    margin: 0;
  }
</style>
