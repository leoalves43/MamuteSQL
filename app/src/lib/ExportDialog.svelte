<script lang="ts">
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

<div class="overlay" role="dialog" aria-modal="true" aria-label="Export result">
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      submit();
    }}
  >
    <h2>Export result</h2>
    <p class="muted">Runs the statement again and saves every row, not only the ones on screen.</p>
    <select bind:value={choice.kind} aria-label="Format">
      {#each EXPORT_KINDS as option}<option value={option.kind}>{option.label}</option>{/each}
    </select>
    {#if choice.kind === 'csv'}
      <div class="row">
        <label>
          Delimiter
          <select bind:value={choice.delimiter}>
            <option value=";">; (semicolon)</option><option value=",">, (comma)</option>
            <option value={'\t'}>Tab</option>
          </select>
        </label>
        <label class="check">
          <input type="checkbox" bind:checked={choice.bom} /> UTF-8 BOM (Excel)
        </label>
      </div>
    {:else if choice.kind === 'sql'}
      <label>Table name <input bind:value={choice.table} placeholder="schema.table" /></label>
    {/if}
    {#each problems as problem}<p class="error">{problem}</p>{/each}
    <div class="row end">
      <button type="button" onclick={oncancel}>Cancel</button>
      <button class="primary" type="submit">Choose file…</button>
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
