<script lang="ts">
  import { t } from './i18n/index.svelte';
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

<div
  class="overlay"
  role="dialog"
  aria-modal="true"
  aria-label={t('te.aria', { name: table.name })}
>
  <div class="dialog">
    <h2>{t('te.title', { name: `${table.schema}.${table.name}` })}</h2>
    <label>{t('te.name')} <input bind:value={edit.name} /></label>

    <h3>{t('te.columns')}</h3>
    {#each edit.columns as item, position}
      <div class="line">
        <input aria-label={t('te.columnName')} bind:value={item.column.name} />
        <input aria-label={t('te.columnType')} bind:value={item.column.type_name} />
        <label class="check">
          <input type="checkbox" bind:checked={item.column.not_null} />
          {t('te.notNull')}
        </label>
        <input
          aria-label={t('te.default')}
          placeholder={t('te.default')}
          value={item.column.default ?? ''}
          oninput={(event) => (item.column.default = event.currentTarget.value || null)}
        />
        <button onclick={() => (edit.columns = removeAt(edit.columns, position))}>✕</button>
      </div>
    {/each}
    <button onclick={() => edit.columns.push({ original: null, column: blankColumn() })}>
      {t('te.addColumn')}
    </button>

    <h3>{t('te.constraints')}</h3>
    {#each edit.constraints as constraint, position}
      <div class="line">
        <input aria-label={t('te.constraintName')} bind:value={constraint.name} />
        <input
          class="grow"
          aria-label={t('te.constraintDef')}
          placeholder="PRIMARY KEY (id)"
          bind:value={constraint.definition}
          oninput={() =>
            (constraint.is_foreign_key = /^\s*FOREIGN KEY/i.test(constraint.definition))}
        />
        <button onclick={() => (edit.constraints = removeAt(edit.constraints, position))}>✕</button>
      </div>
    {/each}
    <button onclick={() => edit.constraints.push(blankConstraint())}>
      {t('te.addConstraint')}
    </button>

    <h3>{t('te.indexes')}</h3>
    {#each edit.indexes as index, position}
      <div class="line">
        <input aria-label={t('te.indexName')} bind:value={index.name} />
        <input
          class="grow"
          aria-label={t('te.indexDef')}
          placeholder={t('te.indexDefHint')}
          bind:value={index.definition}
        />
        <button onclick={() => (edit.indexes = removeAt(edit.indexes, position))}>✕</button>
      </div>
    {/each}
    <button onclick={() => edit.indexes.push(blankIndex())}>{t('te.addIndex')}</button>

    {#each problems as problem}<p class="error">{problem}</p>{/each}
    <p class="muted">{t('te.note')}</p>
    <div class="row">
      <button onclick={oncancel}>{t('common.cancel')}</button>
      <button class="primary" onclick={submit}>{t('common.generateScript')}</button>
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
