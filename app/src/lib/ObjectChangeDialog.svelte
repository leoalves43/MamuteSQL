<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { t } from './i18n/index.svelte';
  import type { ObjectChangeForm } from './objectChange.svelte';
  import type { Script } from './types';

  interface Props {
    form: ObjectChangeForm;
    schemas: string[];
    /** Opens the previewed script in a query tab instead of running it. */
    onscript: (script: Script) => void;
    ondone: () => void;
    oncancel: () => void;
  }
  let { form, schemas, onscript, ondone, oncancel }: Props = $props();

  const names = $derived({ schema: form.object.schema, name: form.object.name });
  const title = $derived(t(`obj.title.${form.action}`, names));

  onMount(() => void form.loadSignatures());

  // Typing must not query the server on every key.
  $effect(() => {
    JSON.stringify(form.request());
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
    {#if form.signatures.length > 1}
      <label>
        {t('obj.signature')}
        <select bind:value={form.signature}>
          <option value={null}>{t('obj.allSignatures', { count: form.signatures.length })}</option>
          {#each form.signatures as signature}
            <option value={signature}>({signature})</option>
          {/each}
        </select>
      </label>
    {/if}
    {#if form.action === 'duplicate'}
      <label>
        {t('obj.targetSchema')}
        <select bind:value={form.targetSchema}>
          {#each schemas as schema}<option value={schema}>{schema}</option>{/each}
        </select>
      </label>
    {/if}
    {#if form.action !== 'drop'}
      <label>{t('obj.newName')} <input bind:value={form.newName} /></label>
    {/if}
    {#if form.action === 'duplicate' && form.object.kind === 'table'}
      <label class="check">
        <input type="checkbox" bind:checked={form.includeData} />
        {t('obj.copyRows')}
      </label>
      <label class="check">
        <input type="checkbox" bind:checked={form.includeForeignKeys} />
        {t('obj.keepFks')}
      </label>
      <label class="check">
        <input type="checkbox" bind:checked={form.includeTriggers} />
        {t('obj.copyTriggers')}
      </label>
    {/if}
    {#if form.action === 'rename'}<p class="muted">{t('obj.renameNote')}</p>{/if}
    {#if form.action === 'drop'}
      <p class="error">{t('obj.dropWarning')}</p>
      <label class="check">
        <input type="checkbox" bind:checked={form.cascade} />
        {t('obj.cascade')}
      </label>
      {#if form.dependents}
        <p class="muted">{t(form.cascade ? 'obj.alsoDropped' : 'obj.blockedBy')}</p>
        <pre>{form.dependents}</pre>
      {/if}
    {/if}
    {#if form.script}
      {#each form.script.notes as note}<p class="muted">{note}</p>{/each}
      <pre aria-label={t('obj.preview')}>{form.script.sql}</pre>
    {/if}
    {#if form.needsTypedName}
      <label>{t('obj.typeName', names)} <input bind:value={form.typed} /></label>
    {/if}
    {#if form.nameProblem}<p class="muted">{form.nameProblem}</p>{/if}
    {#if form.error}<p class="error" role="alert">{form.error}</p>{/if}
    <div class="row">
      <button type="button" onclick={oncancel} disabled={form.busy}>{t('common.cancel')}</button>
      <button
        type="button"
        disabled={!form.script}
        onclick={() => form.script && onscript(form.script)}
      >
        {t('obj.openScript')}
      </button>
      <button class="primary" type="submit" disabled={!form.canRun}>
        {t(`obj.run.${form.action}`)}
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
    width: 560px;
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
  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-muted);
  }
  .check {
    flex-direction: row;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-primary);
  }
  .check input {
    width: auto;
  }
  pre {
    margin: 0;
    max-height: 30vh;
    overflow: auto;
    flex-shrink: 0;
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
  .error {
    color: var(--danger);
    white-space: pre-wrap;
  }
</style>
