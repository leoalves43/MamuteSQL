<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { keyLabel, parseKeyLabel, validateKeybindings, type Keybindings } from './keymap';

  interface Props {
    keys: Keybindings;
    onsave: (keys: Keybindings) => void;
    oncancel: () => void;
  }
  let { keys, onsave, oncancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  let draft = $state<Keybindings>({ run: keyLabel(keys.run), format: keyLabel(keys.format) });
  let error = $state('');

  function save() {
    try {
      onsave(
        validateKeybindings({ run: parseKeyLabel(draft.run), format: parseKeyLabel(draft.format) }),
      );
    } catch (failure) {
      error = failure instanceof Error ? failure.message : String(failure);
    }
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('km.title')}>
  <div class="dialog">
    <h2>{t('km.title')}</h2>
    <label>{t('km.run')} <input bind:value={draft.run} /></label>
    <label>{t('km.format')} <input bind:value={draft.format} /></label>
    <p class="muted">{t('km.syntax')}</p>
    <p class="muted">{t('km.leaveEditor')}</p>
    {#if error}<p class="error">{error}</p>{/if}
    <div class="row">
      <button onclick={oncancel}>{t('common.cancel')}</button>
      <button class="primary" onclick={save}>{t('common.save')}</button>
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
    gap: var(--space-3);
    padding: var(--space-4);
    min-width: 360px;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  label {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-3);
  }
  .row {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .error {
    color: var(--danger);
  }
  .muted {
    color: var(--text-muted);
  }
</style>
