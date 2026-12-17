<script lang="ts">
  import CustomFilterDialog from './CustomFilterDialog.svelte';
  import { floatBy, onBody } from './floating';
  import type { Row } from './gridView';
  import { t } from './i18n/index.svelte';
  import { columnFilterOf, distinctValues, withColumnFilter } from './resultFilter';
  import type { ResultFiltering } from './resultFiltering.svelte';
  import type { ColumnFilter } from './types';

  interface Props {
    column: string;
    index: number;
    /** Rows of the unfiltered result: where the list of values comes from. */
    rows: Row[];
    truncated: boolean;
    duplicated: boolean;
    filtering: ResultFiltering;
  }
  let { column, index, rows, truncated, duplicated, filtering }: Props = $props();

  /** The funnel's box while the list is open. */
  let anchor = $state.raw<DOMRect | null>(null);
  let custom = $state(false);
  let ticked = $state<string[]>([]);
  let nullTicked = $state(false);
  let current = $derived(columnFilterOf(filtering.applied, column));
  // Computed only while the list is open: it walks every loaded row.
  let list = $derived(anchor ? distinctValues(rows, index) : null);

  function toggle(event: MouseEvent & { currentTarget: HTMLButtonElement }) {
    if (anchor) return void (anchor = null);
    ticked = current?.kind === 'values' ? [...current.values] : [];
    nullTicked = current?.kind === 'values' && current.include_null;
    anchor = event.currentTarget.getBoundingClientRect();
  }

  function apply(next: ColumnFilter | null) {
    anchor = null;
    custom = false;
    void filtering.apply(withColumnFilter(filtering.applied, column, next));
  }

  function applyTicked() {
    const none = ticked.length === 0 && !nullTicked;
    apply(none ? null : { column, kind: 'values', values: ticked, include_null: nullTicked });
  }
</script>

<svelte:window
  onkeydown={(event) => event.key === 'Escape' && (anchor = null)}
  onresize={() => (anchor = null)}
/>

<button
  class="funnel"
  class:on={current}
  onclick={toggle}
  disabled={duplicated || filtering.busy || filtering.locked}
  title={duplicated ? t('filter.duplicate') : t('filter.funnel', { column })}
  aria-label={t('filter.funnel', { column })}
  aria-expanded={anchor !== null}
>
  <svg viewBox="0 0 12 12" width="11" height="11" aria-hidden="true">
    <path d="M1 1.5h10L7.2 6.2v4.3L4.8 9V6.2z" />
  </svg>
</button>

{#if anchor && list}
  <div use:onBody class="backdrop" role="presentation" onclick={() => (anchor = null)}></div>
  <div use:floatBy={anchor} class="menu">
    <button class="entry" onclick={() => apply(null)}>{t('filter.all')}</button>
    <button class="entry" onclick={() => ((custom = true), (anchor = null))}>
      {t('filter.custom')}
    </button>
    <div class="values">
      {#if list.hasNull}
        <label><input type="checkbox" bind:checked={nullTicked} /> <em>(NULL)</em></label>
      {/if}
      {#each list.values as value (value)}
        <label><input type="checkbox" {value} bind:group={ticked} /> {value}</label>
      {/each}
    </div>
    {#if list.cut || truncated}<p>{t('filter.partial')}</p>{/if}
    <button class="primary" onclick={applyTicked}>{t('filter.apply')}</button>
  </div>
{/if}
{#if custom}
  <div use:onBody>
    <CustomFilterDialog {column} {current} onapply={apply} oncancel={() => (custom = false)} />
  </div>
{/if}

<style>
  .funnel {
    flex: none;
    border: none;
    background: none;
    padding: 0 var(--space-1);
    color: var(--cor-texto-suave);
    cursor: pointer;
  }
  .funnel svg {
    fill: currentColor;
  }
  .funnel.on {
    color: var(--cor-sobre-acao);
    background: var(--cor-acao);
    border-radius: var(--radius-sm);
  }
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 9;
  }
  .menu {
    position: fixed;
    z-index: 10;
    width: 240px;
    max-height: min(360px, 100vh);
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-2);
    background: var(--cor-superficie);
    color: var(--cor-texto);
    border: 1px solid var(--cor-controle);
    border-radius: var(--radius-md);
    box-shadow: var(--sombra);
    line-height: 1.5;
  }
  .entry {
    flex: none;
    border: none;
    background: none;
    text-align: left;
    color: var(--cor-texto);
  }
  .entry:hover {
    background: var(--cor-destaque-fundo);
  }
  .values {
    flex: 0 1 auto;
    min-height: 0;
    overflow: auto;
    border-block: 1px solid var(--cor-borda);
  }
  label {
    display: block;
    white-space: nowrap;
  }
  p {
    margin: 0;
    color: var(--cor-atencao);
    white-space: normal;
  }
</style>
