<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { QueryBuilder } from './queryBuilder.svelte';

  let { builder }: { builder: QueryBuilder } = $props();
</script>

<div class="cards">
  {#each builder.design.tables as source (source.alias)}
    <fieldset>
      <legend>
        <input
          class="alias"
          value={source.alias}
          onchange={(event) => {
            builder.rename(source, event.currentTarget.value);
            event.currentTarget.value = source.alias;
          }}
          aria-label={t('qb.alias', { name: source.alias })}
        />
        <button
          class="compact"
          onclick={() => builder.removeTable(source.alias)}
          aria-label={t('qb.removeTable', { name: source.alias })}
        >
          ×
        </button>
      </legend>
      {#if source.sub}
        <button class="compact" onclick={() => builder.open('from', source.alias, source.sub!)}>
          {t('qb.editSubquery')}
        </button>
      {:else}
        <span class="muted">{source.schema}.{source.name}</span>
      {/if}
      {#each builder.columnsOf(source.alias) as column (column.name)}
        <label class="check">
          <input
            type="checkbox"
            checked={builder.selected(source.alias, column.name) !== undefined}
            onchange={() => builder.toggleColumn(source.alias, column.name)}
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
    min-width: 200px;
    max-height: 240px;
    overflow: auto;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    background: var(--bg-base);
  }
  input.alias {
    width: 12em;
  }
  .muted {
    color: var(--text-muted);
    font-size: var(--size-small);
  }
</style>
