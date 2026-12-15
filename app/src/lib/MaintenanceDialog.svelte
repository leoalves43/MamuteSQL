<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { CatalogObject, MaintenanceAction } from './types';

  interface Props {
    object: CatalogObject;
    onsubmit: (action: MaintenanceAction) => void;
    oncancel: () => void;
  }
  let { object, onsubmit, oncancel }: Props = $props();

  type Kind = MaintenanceAction['kind'];
  const KINDS: Kind[] = ['analyze', 'vacuum', 'reindex', 'truncate'];
  // TRUNCATE exists for tables only; views have no maintenance at all (the button is hidden).
  const kinds = $derived(object.kind === 'table' ? KINDS : KINDS.filter((k) => k !== 'truncate'));

  let kind = $state<Kind>('analyze');
  let full = $state(false);
  let analyze = $state(false);
  let restartIdentity = $state(false);
  let cascade = $state(false);

  function submit() {
    if (kind === 'vacuum') return onsubmit({ kind, full, analyze });
    if (kind === 'truncate') {
      return onsubmit({ kind, restart_identity: restartIdentity, cascade });
    }
    onsubmit({ kind });
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('mt.aria')}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      submit();
    }}
  >
    <h2>{t('mt.title', { name: `${object.schema}.${object.name}` })}</h2>
    {#each kinds as option (option)}
      <label class="check">
        <input type="radio" name="kind" value={option} bind:group={kind} />
        {t(`mt.${option}`)}
      </label>
    {/each}
    {#if kind === 'vacuum'}
      <label class="check"><input type="checkbox" bind:checked={full} /> {t('mt.full')}</label>
      <label class="check">
        <input type="checkbox" bind:checked={analyze} />
        {t('mt.vacuumAnalyze')}
      </label>
    {:else if kind === 'truncate'}
      <label class="check">
        <input type="checkbox" bind:checked={restartIdentity} />
        {t('mt.restartIdentity')}
      </label>
      <label class="check">
        <input type="checkbox" bind:checked={cascade} />
        {t('mt.cascade')}
      </label>
      <p class="error">{t('mt.warnTruncate')}</p>
    {:else if kind === 'reindex'}
      <p class="muted">{t('mt.warnReindex')}</p>
    {/if}
    <p class="muted">{t('mt.note')}</p>
    <div class="row">
      <button type="button" onclick={oncancel}>{t('common.cancel')}</button>
      <button class="primary" type="submit">{t('common.generateScript')}</button>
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
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-4);
    width: min(520px, 90vw);
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2 {
    margin: 0;
  }
  .row {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .muted {
    color: var(--text-muted);
    margin: 0;
  }
  .error {
    color: var(--danger);
    margin: 0;
  }
</style>
