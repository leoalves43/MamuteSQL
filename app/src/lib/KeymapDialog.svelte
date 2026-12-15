<script lang="ts">
  import { validateKeybindings, type Keybindings } from './keymap';

  interface Props {
    keys: Keybindings;
    onsave: (keys: Keybindings) => void;
    oncancel: () => void;
  }
  let { keys, onsave, oncancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  let draft = $state<Keybindings>({ ...keys });
  let error = $state('');

  function save() {
    try {
      onsave(validateKeybindings({ ...draft }));
    } catch (failure) {
      error = failure instanceof Error ? failure.message : String(failure);
    }
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label="Key mapping">
  <div class="dialog">
    <h2>Key mapping</h2>
    <label>Run query <input bind:value={draft.run} /></label>
    <label>Format SQL <input bind:value={draft.format} /></label>
    <p class="muted">Syntax: modifiers then key, e.g. Mod-Enter, Mod-Alt-l, F5.</p>
    {#if error}<p class="error">{error}</p>{/if}
    <div class="row">
      <button onclick={oncancel}>Cancel</button>
      <button class="primary" onclick={save}>Save</button>
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.7);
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
