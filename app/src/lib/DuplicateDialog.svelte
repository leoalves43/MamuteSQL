<script lang="ts">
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

<div class="overlay" role="dialog" aria-modal="true" aria-label="Duplicate table">
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      submit();
    }}
  >
    <h2>Duplicate {source.schema}.{source.name}</h2>
    <p class="muted">Opens the script in a new tab so you can review it before running.</p>
    <label>
      Target schema
      <select bind:value={request.target_schema}>
        {#each schemas as schema}<option value={schema}>{schema}</option>{/each}
      </select>
    </label>
    <label>New name <input bind:value={request.new_name} /></label>
    <label class="check">
      <input type="checkbox" bind:checked={request.include_data} /> Copy the rows too
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={request.include_foreign_keys} /> Keep foreign keys
    </label>
    {#each problems as problem}<p class="error">{problem}</p>{/each}
    <div class="row">
      <button type="button" onclick={oncancel}>Cancel</button>
      <button class="primary" type="submit">Generate script</button>
    </div>
  </form>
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
