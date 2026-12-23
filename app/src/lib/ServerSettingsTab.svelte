<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { ServerConfig } from './serverConfig.svelte';

  let { config, readOnly }: { config: ServerConfig; readOnly: boolean } = $props();

  const chosen = $derived(config.chosen);
  const locked = $derived(readOnly || chosen?.context === 'internal' || config.busy);
  const choices = $derived(chosen?.kind === 'bool' ? ['on', 'off'] : (chosen?.choices ?? []));
</script>

<input
  type="search"
  bind:value={config.filter}
  placeholder={t('sc.find')}
  aria-label={t('sc.find')}
/>
{#if config.restartPending.length > 0}
  <p class="warn">{t('sc.restartPending', { names: config.restartPending.join(', ') })}</p>
{/if}
<div class="split">
  <ul>
    {#each config.shown as setting (setting.name)}
      <li>
        <button
          class:selected={chosen?.name === setting.name}
          onclick={() => config.choose(setting)}
        >
          <span>{setting.name}</span><span class="muted">{setting.value}</span>
        </button>
      </li>
    {/each}
  </ul>
  <section>
    {#if !chosen}
      <p class="muted">{t('sc.pick')}</p>
    {:else}
      <h3>{chosen.name}</h3>
      <p>{chosen.description}</p>
      <p class="muted">{chosen.category} · {t('sc.source', { source: chosen.source })}</p>
      {#if chosen.context === 'postmaster'}<p class="warn">{t('sc.needsRestart')}</p>{/if}
      {#if chosen.context === 'internal'}<p class="muted">{t('sc.internal')}</p>{/if}
      {#if chosen.name.endsWith('_preload_libraries')}
        <p class="error">{t('sc.preloadRisk')}</p>
      {/if}
      <label>
        {t('sc.value')}
        {#if choices.length > 0}
          <select bind:value={config.draft} disabled={locked}>
            {#each choices as choice (choice)}<option>{choice}</option>{/each}
          </select>
        {:else}
          <input bind:value={config.draft} disabled={locked} />
        {/if}
      </label>
      <div class="row">
        <button class="primary" disabled={locked} onclick={() => config.prepare(config.draft)}>
          {t('sc.change')}
        </button>
        <button disabled={locked} onclick={() => config.prepare(null)}>{t('sc.reset')}</button>
      </div>
      {#if config.pending}
        <pre>{config.pending.script}</pre>
        <div class="row">
          <button class="primary" onclick={() => config.apply()}>{t('sc.apply')}</button>
          <button onclick={() => (config.pending = null)}>{t('common.cancel')}</button>
        </div>
      {/if}
    {/if}
  </section>
</div>

<style>
  .split {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(260px, 2fr) 3fr;
    gap: var(--space-3);
  }
  ul,
  section {
    margin: 0;
    padding: 0;
    overflow: auto;
    list-style: none;
  }
  li button {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    width: 100%;
    border-color: transparent;
    background: none;
    text-align: left;
  }
  li button.selected {
    background: var(--cor-destaque-fundo);
  }
  li span:last-child {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  h3,
  p {
    margin: 0;
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
  pre {
    margin: 0;
    padding: var(--space-2);
    background: var(--bg-base);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    font-family: var(--font-code);
    white-space: pre-wrap;
  }
  .muted {
    color: var(--text-muted);
  }
  .warn {
    color: var(--cor-atencao);
  }
  .error {
    color: var(--danger);
  }
</style>
