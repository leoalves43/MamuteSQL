<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { validateDuplicate } from './objects';
  import type { CatalogObject, DuplicateRequest } from './types';

  interface Props {
    source: CatalogObject;
    schemas: string[];
    onsubmit: (request: DuplicateRequest) => void;
    oncancel: () => void;
  }
  let { source, schemas, onsubmit, oncancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  let request = $state<DuplicateRequest>({
    schema: source.schema,
    name: source.name,
    target_schema: source.schema,
    new_name: `${source.name}_copy`,
    include_data: false,
    include_foreign_keys: true,
  });
  let problems = $state<string[]>([]);

  function submit() {
    problems = validateDuplicate(request);
    if (problems.length === 0) onsubmit($state.snapshot(request));
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('dup.aria')}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      submit();
    }}
  >
    <h2>{t('dup.title', { schema: source.schema, name: source.name })}</h2>
    <p class="muted">{t('dup.note')}</p>
    <label>
      {t('dup.targetSchema')}
      <select bind:value={request.target_schema}>
        {#each schemas as schema}<option value={schema}>{schema}</option>{/each}
      </select>
    </label>
    <label>{t('dup.newName')} <input bind:value={request.new_name} /></label>
    <label class="check">
      <input type="checkbox" bind:checked={request.include_data} />
      {t('dup.copyRows')}
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={request.include_foreign_keys} />
      {t('dup.keepFks')}
    </label>
    {#each problems as problem}<p class="error">{problem}</p>{/each}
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
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: 420px;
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
    justify-content: flex-end;
  }
  .error {
    color: var(--danger);
  }
</style>
