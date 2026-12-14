<script lang="ts">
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
  let range = $derived(visibleRange(scrollTop, viewportHeight, ROW_HEIGHT, rows.length));
  let shown = $derived(rows.slice(range.start, range.end));
  let totalWidth = $derived(NUMBER_WIDTH + columns.length * COLUMN_WIDTH);
</script>

<div
  class="grid"
  bind:clientHeight={viewportHeight}
  onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
  role="table"
  aria-rowcount={rows.length}
>
  <div class="head" style:width="{totalWidth}px">
    <span class="num" style:width="{NUMBER_WIDTH}px">#</span>
    {#each columns as column}<span class="cell" style:width="{COLUMN_WIDTH}px">
        {column}
      </span>{/each}
  </div>
  <div class="body" style:height="{rows.length * ROW_HEIGHT}px" style:width="{totalWidth}px">
    <div class="window" style:transform="translateY({range.start * ROW_HEIGHT}px)">
      {#each shown as row, offset (range.start + offset)}
        <div class="row" role="row">
          <span class="num" style:width="{NUMBER_WIDTH}px">{range.start + offset + 1}</span>
          {#each row as value}
            <span class="cell" class:null={value === null} style:width="{COLUMN_WIDTH}px">
              {value ?? 'NULL'}
            </span>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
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
