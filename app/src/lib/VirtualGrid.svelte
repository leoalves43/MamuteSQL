<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { CellEdits } from './cellEdits.svelte';
  import CellViewer from './CellViewer.svelte';
  import GridCell from './GridCell.svelte';
  import KeyColumnsDialog from './KeyColumnsDialog.svelte';
  import ColumnFunnel from './ColumnFunnel.svelte';
  import FilterBar from './FilterBar.svelte';
  import { nextSort, sortRows, type Cell, type Row, type SortState } from './gridView';
  import type { ResultFiltering } from './resultFiltering.svelte';
  import type { ResultSet } from './types';
  import { visibleRange } from './virtual';

  interface Props {
    /** The unfiltered result. */
    result: ResultSet;
    /** Absent where results cannot be re-queried (script runs): no box, no funnels. */
    filtering?: ResultFiltering;
    filterRefusal?: string | null;
    actions?: Snippet;
    /** Absent where cells cannot be edited (script runs). */
    edits?: CellEdits;
  }
  let { result, filtering, filterRefusal = null, actions, edits }: Props = $props();

  const ROW_HEIGHT = 24;
  const COLUMN_WIDTH = 180;
  const NUMBER_WIDTH = 56;

  let scrollTop = $state(0);
  let viewportHeight = $state(0);
  let sort = $state<SortState | null>(null);
  let inspected = $state<{ column: string; row: number; value: string | null } | null>(null);
  let columns = $derived(result.columns);
  // Filtering happens on the server (filtering.set); sorting stays on the loaded rows.
  let ordered = $derived(sortRows((filtering?.set ?? result).rows, sort));
  let range = $derived(visibleRange(scrollTop, viewportHeight, ROW_HEIGHT, ordered.length));
  let shown = $derived(ordered.slice(range.start, range.end));
  let totalWidth = $derived(NUMBER_WIDTH + columns.length * COLUMN_WIDTH);
  let editing = $state.raw<{ row: Row; column: number } | null>(null);
  let choosingKey = $state(false);

  function view(row: number, column: number, value: Cell) {
    editing = null;
    inspected = { column: columns[column] ?? '', row, value };
  }

  async function open(row: Row, column: number, number: number) {
    const opening = (await edits?.open(column)) ?? 'view';
    if (opening === 'edit') editing = { row, column };
    else if (opening === 'choose-key') choosingKey = true;
    else view(number, column, row[column] ?? null);
  }

  function commit(row: Row, column: number, value: Cell) {
    edits?.set(row, column, value);
    editing = null;
  }
</script>

{#if inspected}
  <CellViewer {...inspected} onclose={() => (inspected = null)} />
{/if}
{#if choosingKey && edits?.info}
  <KeyColumnsDialog
    columns={edits.info.columns.map((column) => column.name)}
    onchoose={(positions) => {
      edits.chooseKey(positions);
      choosingKey = false;
    }}
    oncancel={() => (choosingKey = false)}
  />
{/if}
{#if filtering}<FilterBar {filtering} refusal={filterRefusal} {actions} />{/if}
<div
  class="grid"
  bind:clientHeight={viewportHeight}
  onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
  role="table"
  aria-rowcount={ordered.length}
>
  <div class="head" style:width="{totalWidth}px">
    <span class="num" style:width="{NUMBER_WIDTH}px">#</span>
    {#each columns as column, index}
      <span class="cell heading" style:width="{COLUMN_WIDTH}px">
        <button class="sortable" onclick={() => (sort = nextSort(sort, index))}>
          {column}{#if sort?.column === index}<span class="arrow">
              {sort.direction === 'asc' ? ' ▲' : ' ▼'}
            </span>{/if}
        </button>
        {#if filtering && filterRefusal === null}
          <ColumnFunnel
            {column}
            {index}
            rows={result.rows}
            truncated={result.truncated}
            duplicated={columns.indexOf(column) !== columns.lastIndexOf(column)}
            {filtering}
          />
        {/if}
      </span>
    {/each}
  </div>
  <div class="body" style:height="{ordered.length * ROW_HEIGHT}px" style:width="{totalWidth}px">
    <div class="window" style:transform="translateY({range.start * ROW_HEIGHT}px)">
      {#each shown as row, offset (range.start + offset)}
        <div class="row" role="row">
          <span class="num" style:width="{NUMBER_WIDTH}px">{range.start + offset + 1}</span>
          {#each row as value, columnIndex}
            <GridCell
              value={edits ? edits.valueOf(row, columnIndex) : value}
              width={COLUMN_WIDTH}
              dirty={edits?.isDirty(row, columnIndex) ?? false}
              editing={editing?.row === row && editing.column === columnIndex}
              onopen={() => open(row, columnIndex, range.start + offset + 1)}
              oncommit={(next) => commit(row, columnIndex, next)}
              oncancel={() => (editing = null)}
              onview={() => view(range.start + offset + 1, columnIndex, value)}
            />
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .heading {
    display: flex;
    align-items: center;
  }
  .sortable {
    font: inherit;
    color: inherit;
    background: none;
    border: none;
    padding: 0;
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
</style>
