<script lang="ts">
  import { t } from './i18n/index.svelte';

  interface Props {
    /** Table column behind each result position; null for expressions. */
    columns: (string | null)[];
    onchoose: (positions: number[]) => void;
    oncancel: () => void;
  }
  let { columns, onchoose, oncancel }: Props = $props();

  let ticked = $state<number[]>([]);
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('edit.keyTitle')}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      onchoose([...ticked].sort((a, b) => a - b));
    }}
  >
    <h2>{t('edit.keyTitle')}</h2>
    <p class="muted">{t('edit.keyNote')}</p>
    <div class="columns">
      {#each columns as name, position}
        {#if name !== null}
          <label><input type="checkbox" value={position} bind:group={ticked} /> {name}</label>
        {/if}
      {/each}
    </div>
    <div class="row">
      <button type="button" onclick={oncancel}>{t('common.cancel')}</button>
      <button class="primary" type="submit" disabled={ticked.length === 0}>{t('edit.use')}</button>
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
    width: 420px;
    max-height: 85vh;
    box-sizing: border-box;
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
  .columns {
    overflow: auto;
    min-height: 0;
  }
  label {
    display: block;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    justify-content: flex-end;
  }
</style>
