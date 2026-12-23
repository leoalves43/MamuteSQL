<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { CellEdits } from './cellEdits.svelte';
  import CellViewer from './CellViewer.svelte';
  import GridCell from './GridCell.svelte';
  import KeyColumnsDialog from './KeyColumnsDialog.svelte';
  import ColumnFunnel from './ColumnFunnel.svelte';
  import ColumnGrip from './ColumnGrip.svelte';
  import { columnAt, ColumnWidths, fittedWidth, textMeasure } from './columnWidths.svelte';
  import DropdownMenu from './DropdownMenu.svelte';
  import type { MenuEntry } from './menu';
  import FilterBar from './FilterBar.svelte';
  import RowActions from './RowActions.svelte';
  import { t } from './i18n/index.svelte';
  import { noSelection, selectRow } from './rowSelection';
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
    /** Tells which row is the only one selected (null for none or several): the detail panel. */
    onselect?: (row: Row | null) => void;
    /** Double click on a row; set where cells cannot be edited, since that click edits there. */
    onrowopen?: (row: Row) => void;
  }
  let {
    result,
    filtering,
    filterRefusal = null,
    actions,
    edits,
    onselect,
    onrowopen,
  }: Props = $props();

  const ROW_HEIGHT = 24;
  const NUMBER_WIDTH = 56;

  let scrollTop = $state(0);
  let viewportHeight = $state(0);
  let sort = $state<SortState | null>(null);
  let inspected = $state<{ column: string; row: number; value: string | null } | null>(null);
  let columns = $derived(result.columns);
  // Filtering happens on the server (filtering.set); sorting stays on the loaded rows.
  let ordered = $derived(sortRows((filtering?.set ?? result).rows, sort));
  // New rows stay on top, whatever the sort.
  let added = $derived(edits?.added ?? []);
  let displayed = $derived(added.length ? [...added, ...ordered] : ordered);
  let range = $derived(visibleRange(scrollTop, viewportHeight, ROW_HEIGHT, displayed.length));
  let shown = $derived(displayed.slice(range.start, range.end));
  let selection = $state.raw(noSelection);
  // Rows of an earlier result may linger in the selection: only shown ones count.
  let selected = $derived(displayed.filter((row) => selection.rows.has(row)));
  $effect(() => onselect?.(selected.length === 1 ? (selected[0] ?? null) : null));
  let grid = $state<HTMLDivElement>();
  /** Rows waiting for the user to say which columns identify them. */
  let deleting: Row[] = [];
  const columnWidths = new ColumnWidths();
  let widths = $derived(columnWidths.of(columns));
  let totalWidth = $derived(widths.reduce((sum, width) => sum + width, NUMBER_WIDTH));
  let menu = $state<ReturnType<typeof DropdownMenu>>();
  /** The column the context menu was opened on; null on the row numbers. */
  let menuColumn = $state<number | null>(null);
  let menuEntries = $derived<MenuEntry[]>([
    {
      kind: 'item',
      id: 'fit-column',
      label: t('grid.fitColumn'),
      disabled: menuColumn === null,
      onselect: () => menuColumn !== null && fit([menuColumn]),
    },
    {
      kind: 'item',
      id: 'fit-all',
      label: t('grid.fitAll'),
      onselect: () => fit([...columns.keys()]),
    },
  ]);

  /** Widens or narrows the columns to their longest loaded text, edits included. */
  function fit(indexes: number[]) {
    if (!grid) return;
    const measure = textMeasure(grid);
    for (const index of indexes) {
      const values = displayed.map((row) =>
        edits ? edits.valueOf(row, index) : (row[index] ?? null),
      );
      columnWidths.set(columns, index, fittedWidth(columns[index] ?? '', values, measure));
    }
  }

  function openMenu(event: MouseEvent) {
    // A cell being edited keeps the browser's menu, with copy and paste.
    if (!grid || event.target instanceof HTMLTextAreaElement) return;
    event.preventDefault();
    const x = event.clientX - grid.getBoundingClientRect().left + grid.scrollLeft;
    menuColumn = columnAt(x, widths, NUMBER_WIDTH);
    menu?.showAt(event.clientX, event.clientY);
  }
  let editing = $state.raw<{ row: Row; column: number } | null>(null);
  let choosingKey = $state(false);

  function view(row: number, column: number, value: Cell) {
    editing = null;
    inspected = { column: columns[column] ?? '', row, value };
  }

  async function open(row: Row, column: number, number: number) {
    const opening = (await edits?.open(column, row)) ?? 'view';
    if (opening === 'edit') editing = { row, column };
    else if (opening === 'choose-key') choosingKey = true;
    else view(number, column, edits ? edits.valueOf(row, column) : (row[column] ?? null));
  }

  async function remove(rows: Row[]) {
    deleting = rows;
    if ((await edits?.remove(rows)) === 'choose-key') choosingKey = true;
    else selection = noSelection;
  }

  function chooseKey(positions: number[]) {
    edits?.chooseKey(positions);
    choosingKey = false;
    if (deleting.length) void remove(deleting);
  }

  function cancelKey() {
    choosingKey = false;
    deleting = [];
  }

  function select(row: Row, event: MouseEvent) {
    const keys = { ctrl: event.ctrlKey || event.metaKey, shift: event.shiftKey };
    selection = selectRow(selection, displayed, row, keys);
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
    onchoose={chooseKey}
    oncancel={cancelKey}
  />
{/if}
{#if filtering}
  <FilterBar {filtering} refusal={filterRefusal} actions={edits ? editingActions : actions} />
{/if}
{#snippet editingActions()}
  {#if edits}
    <RowActions {edits} {selected} onadded={() => grid?.scrollTo({ top: 0 })} ondelete={remove} />
  {/if}
  {@render actions?.()}
{/snippet}
<div
  class="grid"
  bind:this={grid}
  bind:clientHeight={viewportHeight}
  onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
  oncontextmenu={openMenu}
  role="table"
  aria-rowcount={displayed.length}
>
  <div class="head" style:width="{totalWidth}px">
    <span class="num" style:width="{NUMBER_WIDTH}px">#</span>
    {#each columns as column, index}
      <span class="cell heading" style:width="{widths[index]}px">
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
        <ColumnGrip
          {column}
          width={widths[index]!}
          onresize={(width) => columnWidths.set(columns, index, width)}
          onfit={() => fit([index])}
        />
      </span>
    {/each}
  </div>
  <div class="body" style:height="{displayed.length * ROW_HEIGHT}px" style:width="{totalWidth}px">
    <div class="window" style:transform="translateY({range.start * ROW_HEIGHT}px)">
      {#each shown as row, offset (range.start + offset)}
        {@const fresh = edits?.isNew(row) ?? false}
        {@const number = range.start + offset + 1 - added.length}
        <!-- svelte-ignore a11y_no_static_element_interactions, a11y_interactive_supports_focus -->
        <div
          class="row"
          role="row"
          ondblclick={() => onrowopen?.(row)}
          class:fresh
          class:removed={edits?.isRemoved(row)}
          class:selected={selection.rows.has(row)}
        >
          {#if edits}
            <button
              class="num"
              style:width="{NUMBER_WIDTH}px"
              aria-pressed={selection.rows.has(row)}
              title={t('row.selectHint')}
              onclick={(event) => select(row, event)}
            >
              {fresh ? '+' : number}
            </button>
          {:else}
            <span class="num" style:width="{NUMBER_WIDTH}px">{number}</span>
          {/if}
          {#each row as value, columnIndex}
            {@const dirty = edits?.isDirty(row, columnIndex) ?? false}
            <GridCell
              value={edits ? edits.valueOf(row, columnIndex) : value}
              width={widths[columnIndex]!}
              {dirty}
              placeholder={fresh && !dirty ? t('row.default') : null}
              editing={editing?.row === row && editing.column === columnIndex}
              onopen={() => open(row, columnIndex, number)}
              oncommit={(next) => commit(row, columnIndex, next)}
              oncancel={() => (editing = null)}
              onview={() =>
                view(number, columnIndex, edits ? edits.valueOf(row, columnIndex) : value)}
            />
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>

<DropdownMenu bind:this={menu} entries={menuEntries} ariaLabel={t('grid.menu')} variant="hidden">
  ⋯
</DropdownMenu>

<style>
  .heading {
    display: flex;
    align-items: center;
    position: relative;
    box-sizing: border-box;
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
  button.num {
    font: inherit;
    line-height: inherit;
    background: none;
    border-width: 0 1px 0 0;
    border-radius: 0;
    cursor: pointer;
  }
  .selected {
    background: var(--cor-destaque-fundo);
  }
  .selected .num {
    color: var(--cor-destaque);
  }
  .fresh .num {
    color: var(--cor-sucesso);
  }
  .removed .num {
    color: var(--cor-erro);
  }
  .removed :global(.cell) {
    text-decoration: line-through;
    color: var(--text-muted);
  }
</style>
