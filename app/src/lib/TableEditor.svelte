<script lang="ts">
  import {
    blankColumn,
    blankConstraint,
    blankIndex,
    editFromDefinition,
    validateTableEdit,
  } from './tableEdit';
  import type { TableDef, TableEdit } from './types';

  interface Props {
    table: TableDef;
    onsubmit: (edit: TableEdit) => void;
    oncancel: () => void;
  }
  let { table, onsubmit, oncancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  let edit = $state<TableEdit>(editFromDefinition(table));
  let problems = $state<string[]>([]);

  function submit() {
    problems = validateTableEdit(edit);
    if (problems.length === 0) onsubmit($state.snapshot(edit));
  }

  const removeAt = <T,>(items: T[], position: number) => items.filter((_, i) => i !== position);
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label="Edit table {table.name}">
  <div class="dialog">
    <h2>Edit {table.schema}.{table.name}</h2>
    <label>Name <input bind:value={edit.name} /></label>

    <h3>Columns</h3>
    {#each edit.columns as item, position}
      <div class="line">
        <input aria-label="Column name" bind:value={item.column.name} />
        <input aria-label="Column type" bind:value={item.column.type_name} />
        <label class="check">
          <input type="checkbox" bind:checked={item.column.not_null} /> NOT NULL
        </label>
        <input
          aria-label="Default"
          placeholder="default"
          value={item.column.default ?? ''}
          oninput={(event) => (item.column.default = event.currentTarget.value || null)}
        />
        <button onclick={() => (edit.columns = removeAt(edit.columns, position))}>✕</button>
      </div>
    {/each}
    <button onclick={() => edit.columns.push({ original: null, column: blankColumn() })}>
      + Column
    </button>

    <h3>Constraints</h3>
    {#each edit.constraints as constraint, position}
      <div class="line">
        <input aria-label="Constraint name" bind:value={constraint.name} />
        <input
          class="grow"
          aria-label="Constraint definition"
          placeholder="PRIMARY KEY (id)"
          bind:value={constraint.definition}
          oninput={() =>
            (constraint.is_foreign_key = /^\s*FOREIGN KEY/i.test(constraint.definition))}
        />
        <button onclick={() => (edit.constraints = removeAt(edit.constraints, position))}>✕</button>
      </div>
    {/each}
    <button onclick={() => edit.constraints.push(blankConstraint())}>+ Constraint</button>

    <h3>Indexes</h3>
    {#each edit.indexes as index, position}
      <div class="line">
        <input aria-label="Index name" bind:value={index.name} />
        <input
          class="grow"
          aria-label="Index definition"
          placeholder="CREATE INDEX name ON schema.table (column)"
          bind:value={index.definition}
        />
        <button onclick={() => (edit.indexes = removeAt(edit.indexes, position))}>✕</button>
      </div>
    {/each}
    <button onclick={() => edit.indexes.push(blankIndex())}>+ Index</button>

    {#each problems as problem}<p class="error">{problem}</p>{/each}
    <p class="muted">Generates a script you review in a new tab; nothing runs now.</p>
    <div class="row">
      <button onclick={oncancel}>Cancel</button>
      <button class="primary" onclick={submit}>Generate script</button>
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
    gap: var(--space-2);
    padding: var(--space-4);
    width: min(860px, 94vw);
    max-height: 88vh;
    overflow: auto;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2,
  h3 {
    margin: 0;
  }
  .line {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .grow {
    flex: 1;
  }
  .row {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .error {
    color: var(--danger);
    margin: 0;
  }
  .muted {
    color: var(--text-muted);
  }
</style>
