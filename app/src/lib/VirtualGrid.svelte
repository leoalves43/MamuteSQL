<script lang="ts">
  import CellViewer from './CellViewer.svelte';
  import { t } from './i18n/index.svelte';
  import { filterRows, nextSort, sortRows, type SortState } from './gridView';
  import { visibleRange } from './virtual';

  interface Props {
    columns: string[];
    rows: (string | null)[][];
  }
  let { columns, rows }: Props = $props();

  const ROW_HEIGHT = 24;
  const COLUMN_WIDTH = 180;
  const NUMBER_WIDTH = 56;

  let scrollTop = $state(0);
  let viewportHeight = $state(0);
  let filterText = $state('');
  let sort = $state<SortState | null>(null);
  let inspected = $state<{ column: string; row: number; value: string | null } | null>(null);
  // Client-side on the loaded rows only (capped at 50k); never re-runs the query.
  let view = $derived(sortRows(filterRows(rows, filterText), sort));
  let range = $derived(visibleRange(scrollTop, viewportHeight, ROW_HEIGHT, view.length));
  let shown = $derived(view.slice(range.start, range.end));
  let totalWidth = $derived(NUMBER_WIDTH + columns.length * COLUMN_WIDTH);
</script>

{#if inspected}
  <CellViewer {...inspected} onclose={() => (inspected = null)} />
{/if}
<div class="tools">
  <input
    type="search"
    placeholder={t('grid.filter')}
    aria-label={t('grid.filter')}
    bind:value={filterText}
  />
  {#if filterText.trim() !== ''}<span class="count">
      {t('grid.count', { shown: view.length, total: rows.length })}
    </span>{/if}
</div>
<div
  class="grid"
  bind:clientHeight={viewportHeight}
  onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
  role="table"
  aria-rowcount={view.length}
>
  <div class="head" style:width="{totalWidth}px">
    <span class="num" style:width="{NUMBER_WIDTH}px">#</span>
    {#each columns as column, index}
      <button
        class="cell sortable"
        style:width="{COLUMN_WIDTH}px"
        onclick={() => (sort = nextSort(sort, index))}
      >
        {column}{#if sort?.column === index}<span class="arrow">
            {sort.direction === 'asc' ? ' ▲' : ' ▼'}
          </span>{/if}
      </button>
    {/each}
  </div>
  <div class="body" style:height="{view.length * ROW_HEIGHT}px" style:width="{totalWidth}px">
    <div class="window" style:transform="translateY({range.start * ROW_HEIGHT}px)">
      {#each shown as row, offset (range.start + offset)}
        <div class="row" role="row">
          <span class="num" style:width="{NUMBER_WIDTH}px">{range.start + offset + 1}</span>
          {#each row as value, columnIndex}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <span
              class="cell"
              class:null={value === null}
              style:width="{COLUMN_WIDTH}px"
              ondblclick={() =>
                (inspected = {
                  column: columns[columnIndex] ?? '',
                  row: range.start + offset + 1,
                  value,
                })}
            >
              {value ?? 'NULL'}
            </span>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    background: var(--bg-raised);
    border-bottom: 1px solid var(--border-subtle);
  }
  .count {
    color: var(--text-muted);
  }
  .sortable {
    font: inherit;
    color: inherit;
    background: none;
    border: none;
    border-right: 1px solid var(--border-subtle);
    text-align: left;
    cursor: pointer;
  }
  .sortable:hover {
    color: var(--text-primary);
  }
  .arrow {
    color: var(--accent-primary);
  }
  .grid {
    /* min-height 0 lets the flex parent clamp us; otherwise the 2.4M px body inflates the viewport
       and every row renders (found by the 100k-row browser test). */
    flex: 1 1 0;
    min-height: 0;
    height: 100%;
    overflow: auto;
    font-family: var(--font-code);
  }
  .head {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    background: var(--bg-raised);
    color: var(--text-muted);
  }
  .row {
    display: flex;
    height: var(--row-height);
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .head,
  .row {
    line-height: var(--row-height);
  }
  .cell,
  .num {
    flex: none;
    padding: 0 var(--space-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    border-right: 1px solid var(--border-subtle);
  }
  .num {
    color: var(--text-muted);
    text-align: right;
  }
  .null {
    color: var(--text-muted);
    font-style: italic;
  }
</style>
