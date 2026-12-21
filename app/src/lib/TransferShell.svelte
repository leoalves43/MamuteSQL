<script lang="ts">
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';
  import { t } from './i18n/index.svelte';
  import type { TransferRun } from './backup.svelte';
  import type { ToolsStatus } from './backupApi';

  interface Props {
    title: string;
    run: TransferRun;
    runLabel: string;
    canRun: boolean;
    danger?: boolean;
    /** Shown when the run ends well. */
    success: string;
    onrun: () => void;
    onclose: () => void;
    children: Snippet;
  }
  let {
    title,
    run,
    runLabel,
    canRun,
    danger = false,
    success,
    onrun,
    onclose,
    children,
  }: Props = $props();

  let status = $state<ToolsStatus | null>(null);
  let output: HTMLPreElement | undefined = $state();

  async function checkTools() {
    status = await run.backend.tools(run.toolsFolder);
  }

  async function pickFolder() {
    const folder = await run.backend.pickToolsFolder();
    if (!folder) return;
    run.useFolder(folder);
    await checkTools();
  }

  async function useBundled() {
    run.useFolder(null);
    await checkTools();
  }

  onMount(() => void checkTools());

  // The newest line stays in view.
  $effect(() => {
    run.lines.length;
    if (output) output.scrollTop = output.scrollHeight;
  });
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
    <fieldset disabled={run.running}>
      {@render children()}
    </fieldset>
    <div class="tools">
      {#if status?.problem}
        <p class="error">{status.problem}</p>
      {:else if status?.version}
        <p class="muted" title={status.folder}>
          {t('bk.tools', { version: Math.floor(status.version / 10000) })}
        </p>
      {/if}
      <button type="button" onclick={pickFolder} disabled={run.running}>
        {t('bk.otherTools')}
      </button>
      {#if run.toolsFolder}
        <button type="button" onclick={useBundled} disabled={run.running}>
          {t('bk.bundledTools')}
        </button>
      {/if}
    </div>
    {#if run.lines.length > 0}
      <pre bind:this={output} aria-label={t('bk.output')}>{run.lines.join('\n')}</pre>
    {/if}
    {#if run.running}<p class="muted" role="status">{t('bk.running')}</p>{/if}
    {#if run.cancelled}<p class="muted" role="status">{t('bk.cancelled')}</p>{/if}
    {#if run.done}<p class="ok" role="status">{success}</p>{/if}
    {#if run.error}<p class="error" role="alert">{run.error}</p>{/if}
    <div class="row">
      {#if run.running}
        <button type="button" onclick={() => run.cancel()}>{t('bk.cancelRun')}</button>
      {:else}
        <button type="button" onclick={onclose}>{t('common.close')}</button>
      {/if}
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
    white-space: pre-wrap;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .dialog :global(label) {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-muted);
  }
  .dialog :global(label.check) {
    flex-direction: row;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-primary);
  }
  .dialog :global(label.check input) {
    width: auto;
  }
  .dialog :global(.file) {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .dialog :global(.file span) {
    overflow-wrap: anywhere;
  }
  .tools,
  .row {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }
  .tools {
    font-size: var(--size-small);
  }
  .row {
    justify-content: flex-end;
  }
  pre {
    margin: 0;
    max-height: 25vh;
    overflow: auto;
    flex-shrink: 0;
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    font-family: var(--font-code);
    font-size: var(--size-small);
    white-space: pre-wrap;
  }
  .ok {
    color: var(--cor-sucesso);
  }
  .error {
    color: var(--danger);
  }
</style>
