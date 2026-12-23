<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from './i18n/index.svelte';
  import type { ServerConfig } from './serverConfig.svelte';

  let { config, readOnly }: { config: ServerConfig; readOnly: boolean } = $props();

  let confirming = $state(false);
  const viewOnly = $derived(readOnly || config.hba?.editable === false);

  function save() {
    confirming = false;
    void config.saveHba();
  }

  // Coming back to the tab keeps what was typed.
  onMount(() => {
    if (!config.hba) void config.loadHba();
  });
</script>

{#if config.hba}
  <p class="muted">{config.hba.path}</p>
  <p class="muted">{viewOnly ? t('sc.hbaViewOnly') : t('sc.hbaHint')}</p>
  <textarea
    bind:value={config.hbaText}
    readonly={viewOnly}
    spellcheck="false"
    wrap="off"
    aria-label="pg_hba.conf"></textarea>
  {#if config.backup}<p class="ok">{t('sc.hbaSaved', { file: config.backup })}</p>{/if}
  {#if confirming}
    <p class="warn">{t('sc.hbaConfirm')}</p>
    <div class="row">
      <button class="primary" onclick={save}>{t('sc.hbaSave')}</button>
      <button onclick={() => (confirming = false)}>{t('common.cancel')}</button>
    </div>
  {:else}
    <div class="row">
      <button
        class="primary"
        disabled={viewOnly || !config.hbaChanged || config.busy}
        onclick={() => (confirming = true)}
      >
        {t('sc.hbaSave')}
      </button>
      <button disabled={config.busy} onclick={() => config.loadHba()}>{t('sc.hbaReload')}</button>
    </div>
  {/if}
{:else if !config.error}
  <p class="muted">{t('er.loading')}</p>
{/if}

<style>
  textarea {
    flex: 1;
    min-height: 0;
    resize: none;
    padding: var(--space-2);
    background: var(--bg-base);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    font-family: var(--font-code);
  }
  p {
    margin: 0;
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
  .muted {
    color: var(--text-muted);
  }
  .warn {
    color: var(--cor-atencao);
  }
  .ok {
    color: var(--cor-sucesso);
  }
</style>
