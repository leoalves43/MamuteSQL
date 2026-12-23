<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();
</script>

<div class="cards">
  {#each builder.design.tables as table (table.name)}
    <fieldset>
      <legend>
        {table.name}
        <button
          class="compact"
          onclick={() => builder.removeTable(table.name)}
          aria-label={t('qb.removeTable', { name: table.name })}
        >
          ×
        </button>
      </legend>
      {#each builder.columnsOf(table.name) as column (column.name)}
        <label class="check">
          <input
            type="checkbox"
            checked={builder.selected(table.name, column.name) !== undefined}
            onchange={() => builder.toggleColumn(table.name, column.name)}
          />
          {column.name} <span class="muted">{column.type_name}</span>
        </label>
      {/each}
    </fieldset>
  {/each}
</div>

<style>
  .cards {
    display: flex;
    gap: var(--space-2);
    overflow-x: auto;
    flex-shrink: 0;
  }
  fieldset {
    display: flex;
    flex-direction: column;
    min-width: 180px;
    max-height: 220px;
    overflow: auto;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    background: var(--bg-base);
  }
  .muted {
    color: var(--text-muted);
    font-size: var(--size-small);
  }
</style>
