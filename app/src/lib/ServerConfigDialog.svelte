<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import { ServerConfig } from './serverConfig.svelte';
  import ServerHbaTab from './ServerHbaTab.svelte';
  import ServerSettingsTab from './ServerSettingsTab.svelte';
  import type { ServerEntry } from './types';

  interface Props {
    server: ServerEntry;
    database: string;
    onclose: () => void;
  }
  let { server, database, onclose }: Props = $props();

  const config = untrack(
    () => new ServerConfig(api.serverConfig, { serverId: server.id, database }),
  );
  let tab = $state<'settings' | 'hba'>('settings');
  /** The first close with unsaved text only warns. */
  let warned = $state(false);

  function close() {
    if (config.hbaChanged && !warned) return void (warned = true);
    onclose();
  }

  onMount(() => void config.loadSettings());
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('sc.title')}>
  <div class="dialog">
    <div class="bar">
      <h2>{t('sc.title')} · {server.host}:{server.port}</h2>
      <button class:selected={tab === 'settings'} onclick={() => (tab = 'settings')}>
        {t('sc.settings')}
      </button>
      <button class:selected={tab === 'hba'} onclick={() => (tab = 'hba')}>{t('sc.access')}</button>
      <span class="grow"></span>
      <button onclick={close}>{t('common.close')}</button>
    </div>
    {#if warned && config.hbaChanged}<p class="error">{t('sc.unsaved')}</p>{/if}
    {#if server.read_only}<p class="muted">{t('sc.readOnly')}</p>{/if}
    {#if config.error}<p class="error" role="alert">{config.error}</p>{/if}
    {#if tab === 'settings'}
      <ServerSettingsTab {config} readOnly={server.read_only} />
    {:else}
      <ServerHbaTab {config} readOnly={server.read_only} />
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
    padding: var(--space-3);
    width: 88vw;
    height: 86vh;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  h2 {
    margin: 0;
    font-size: var(--size-base);
  }
  .selected {
    background: var(--cor-destaque-fundo);
  }
  .grow {
    flex: 1;
  }
  p {
    margin: 0;
  }
  .muted {
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
