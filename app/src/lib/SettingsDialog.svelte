<script lang="ts">
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import { applyPreferences, buildBundle, parseBundle, planImport } from './settingsBundle';

  interface Props {
    onclose: () => void;
    /** Called after an import changed servers or preferences so the app can reload its state. */
    onimported: () => void;
  }
  let { onclose, onimported }: Props = $props();

  let message = $state('');
  let error = $state('');
  let imported = $state(false);
  let fileInput: HTMLInputElement | undefined = $state();

  async function exportSettings() {
    error = message = '';
    try {
      const path = await api.pickSavePath('mamutesql-settings.json', 'json');
      if (!path) return;
      const bundle = buildBundle(localStorage, await api.listServers());
      await api.writeSettingsFile(path, JSON.stringify(bundle, null, 2));
      message = t('st.saved', { path });
    } catch (failure) {
      error = String(failure);
    }
  }

  async function importFile(file: File) {
    error = message = '';
    try {
      const bundle = parseBundle(await file.text());
      const plan = planImport(bundle, await api.listServers());
      for (const server of plan.newServers) await api.saveServer(server);
      applyPreferences(localStorage, bundle.preferences);
      message = t('st.imported', { added: plan.newServers.length, skipped: plan.skippedServers });
      imported = true;
      onimported();
    } catch (failure) {
      error = t('st.invalid', { name: file.name, reason: String(failure) });
    }
  }

  function onPicked(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (file) void importFile(file);
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('st.aria')}>
  <div class="dialog">
    <h2>{t('st.title')}</h2>
    <p class="muted">{t('st.intro')}</p>
    <p class="muted">{t('st.passwordNote')}</p>
    <div class="row">
      <button onclick={exportSettings}>{t('st.export')}</button>
      <button onclick={() => fileInput?.click()}>{t('st.import')}</button>
      <input
        bind:this={fileInput}
        type="file"
        accept="application/json,.json"
        hidden
        onchange={onPicked}
      />
    </div>
    {#if message}<p>{message}</p>{/if}
    {#if error}<p class="error">{error}</p>{/if}
    <div class="row end">
      {#if imported}<button onclick={() => location.reload()}>{t('st.reload')}</button>{/if}
      <button onclick={onclose}>{t('common.close')}</button>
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
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-4);
    width: min(520px, 92vw);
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
  }
  .end {
    justify-content: flex-end;
  }
  .muted {
    color: var(--text-muted);
    margin: 0;
  }
  .error {
    color: var(--danger);
  }
</style>
