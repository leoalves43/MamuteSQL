<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { defaultChoice, EXPORT_KINDS, validateChoice, type ExportChoice } from './exportFormat';

  interface Props {
    onexport: (choice: ExportChoice) => void;
    oncancel: () => void;
  }
  let { onexport, oncancel }: Props = $props();

  let choice = $state<ExportChoice>({ ...defaultChoice });
  let problems = $state<string[]>([]);

  function submit() {
    problems = validateChoice(choice);
    if (problems.length === 0) onexport($state.snapshot(choice));
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('ex.aria')}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      submit();
    }}
  >
    <h2>{t('ex.title')}</h2>
    <p class="muted">{t('ex.note')}</p>
    <select bind:value={choice.kind} aria-label={t('ex.format')}>
      {#each EXPORT_KINDS as kind}<option value={kind}>{t(`ex.kind.${kind}`)}</option>{/each}
    </select>
    {#if choice.kind === 'csv'}
      <div class="row">
        <label>
          {t('ex.delimiter')}
          <select bind:value={choice.delimiter}>
            <option value=";">{t('ex.semicolon')}</option><option value=",">{t('ex.comma')}</option>
            <option value={'\t'}>{t('ex.tab')}</option>
          </select>
        </label>
        <label class="check">
          <input type="checkbox" bind:checked={choice.bom} />
          {t('ex.bom')}
        </label>
      </div>
    {:else if choice.kind === 'sql'}
      <label>
        {t('ex.tableName')} <input bind:value={choice.table} placeholder={t('ex.tableHint')} />
      </label>
    {/if}
    {#each problems as problem}<p class="error">{problem}</p>{/each}
    <div class="row end">
      <button type="button" onclick={oncancel}>{t('common.cancel')}</button>
      <button class="primary" type="submit">{t('ex.choose')}</button>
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
    width: 440px;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: 15px;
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
  .row {
    display: flex;
    gap: var(--space-3);
    align-items: end;
  }
  .row.end {
    justify-content: flex-end;
  }
  .error {
    color: var(--danger);
  }
</style>
