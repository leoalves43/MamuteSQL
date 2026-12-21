<script lang="ts">
  import { untrack } from 'svelte';
  import { t } from './i18n/index.svelte';
  import type { TriggerForm } from './triggerChange.svelte';

  interface Props {
    form: TriggerForm;
    ondone: () => void;
    oncancel: () => void;
  }
  let { form, ondone, oncancel }: Props = $props();

  const title = $derived(t(`tg.title.${form.action}`, { name: form.name }));

  // Typing must not query the backend on every key.
  $effect(() => {
    JSON.stringify(form.change());
    const timer = setTimeout(() => untrack(() => void form.refresh()), 250);
    return () => clearTimeout(timer);
  });

  async function run() {
    if (await form.run()) ondone();
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={title}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      void run();
    }}
  >
    <h2>{title}</h2>
    {#if form.editsSql}
      <textarea aria-label={t('tg.statement')} rows="10" spellcheck="false" bind:value={form.sql}
      ></textarea>
      {#if form.action === 'replace'}<p class="muted">{t('tg.replaceNote')}</p>{/if}
    {/if}
    {#if form.script}
      <p class="muted">{t('obj.preview')}</p>
      <pre>{form.script}</pre>
    {/if}
    {#if form.needsTypedName}
      <label>{t('obj.typeName', { name: form.name })} <input bind:value={form.typed} /></label>
    {/if}
    {#if form.error}<p class="error" role="alert">{form.error}</p>{/if}
    <div class="row">
      <button type="button" onclick={oncancel} disabled={form.busy}>{t('common.cancel')}</button>
      <button class="primary" type="submit" disabled={!form.canRun}>
        {t(`tg.run.${form.action}`)}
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
    width: 640px;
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
  p {
    margin: 0;
  }
  textarea,
  textarea {
    background: var(--bg-base);
    color: var(--cor-texto);
    border: 1px solid var(--cor-controle);
    border-radius: var(--radius-sm);
    padding: var(--space-3);
    resize: vertical;
  }
  pre {
    font-family: var(--font-code);
    font-size: var(--size-small);
  }
  pre {
    margin: 0;
    max-height: 30vh;
    overflow: auto;
    flex-shrink: 0;
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    white-space: pre-wrap;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    justify-content: flex-end;
  }
  .error {
    color: var(--danger);
    white-space: pre-wrap;
  }
</style>
