<script lang="ts">
  import { untrack } from 'svelte';
  import DropdownMenu from './DropdownMenu.svelte';
  import { t } from './i18n/index.svelte';
  import type { MenuEntry } from './menu';
  import { FILTER_OPERATORS, type ColumnFilter, type FilterOperator } from './types';

  interface Props {
    column: string;
    current: ColumnFilter | undefined;
    onapply: (next: ColumnFilter) => void;
    oncancel: () => void;
  }
  let { column, current, onapply, oncancel }: Props = $props();

  // The dialog edits a copy taken when it opens.
  const start = untrack(() => (current?.kind === 'custom' ? current : null));
  let firstOperator = $state<FilterOperator>(start?.first.operator ?? '=');
  let firstValue = $state(start?.first.value ?? '');
  let joiner = $state<'and' | 'or'>(start?.second?.[0] ?? 'and');
  let secondOperator = $state<FilterOperator>(start?.second?.[1].operator ?? '=');
  let secondValue = $state(start?.second?.[1].value ?? '');

  const entries = (chosen: FilterOperator, pick: (operator: FilterOperator) => void): MenuEntry[] =>
    FILTER_OPERATORS.map((operator) => ({
      kind: 'item',
      id: operator,
      label: operator,
      checked: operator === chosen,
      onselect: () => pick(operator),
    }));

  // An empty second value means "one condition only".
  function submit(event: SubmitEvent) {
    event.preventDefault();
    const first = { operator: firstOperator, value: firstValue };
    const other = { operator: secondOperator, value: secondValue };
    const second: ['and' | 'or', typeof other] | null = secondValue ? [joiner, other] : null;
    onapply({ column, kind: 'custom', first, second });
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('filter.custom')}>
  <form class="dialog" onsubmit={submit}>
    <p>{t('filter.where', { column })}</p>
    <div class="line">
      <DropdownMenu
        entries={entries(firstOperator, (o) => (firstOperator = o))}
        ariaLabel={firstOperator}
      >
        {firstOperator} ▾
      </DropdownMenu>
      <!-- svelte-ignore a11y_autofocus -->
      <input autofocus bind:value={firstValue} aria-label={t('filter.value')} />
    </div>
    <div class="line">
      <label><input type="radio" value="and" bind:group={joiner} /> {t('filter.and')}</label>
      <label><input type="radio" value="or" bind:group={joiner} /> {t('filter.or')}</label>
    </div>
    <div class="line">
      <DropdownMenu
        entries={entries(secondOperator, (o) => (secondOperator = o))}
        ariaLabel={secondOperator}
      >
        {secondOperator} ▾
      </DropdownMenu>
      <input
        bind:value={secondValue}
        placeholder={t('filter.second')}
        aria-label={t('filter.second')}
      />
    </div>
    <div class="line end">
      <button type="button" onclick={oncancel}>{t('common.cancel')}</button>
      <button type="submit" class="primary">{t('filter.apply')}</button>
    </div>
  </form>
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
    width: 420px;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-5);
    background: var(--cor-superficie);
    color: var(--cor-texto);
    border-radius: var(--radius-md);
    box-shadow: var(--sombra);
    font-family: var(--font-ui, inherit);
    line-height: 1.5;
  }
  p {
    margin: 0;
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .line input:not([type='radio']) {
    flex: 1;
  }
  .end {
    justify-content: flex-end;
  }
</style>
