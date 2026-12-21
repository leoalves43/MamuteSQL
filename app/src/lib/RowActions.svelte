<script lang="ts">
  import type { CellEdits } from './cellEdits.svelte';
  import type { Row } from './gridView';
  import { t } from './i18n/index.svelte';

  interface Props {
    edits: CellEdits;
    selected: Row[];
    /** A new row appeared at the top of the grid. */
    onadded: () => void;
    ondelete: (rows: Row[]) => void;
  }
  let { edits, selected, onadded, ondelete }: Props = $props();

  let blocked = $derived(edits.saving || Boolean(edits.info?.refusal));
  let restorable = $derived(selected.length > 0 && selected.every((row) => edits.isRemoved(row)));

  async function add() {
    if (await edits.addRow()) onadded();
  }

  async function duplicate() {
    await edits.duplicate(selected);
    onadded();
  }
</script>

<button class="compact" onclick={add} disabled={blocked}>{t('row.new')}</button>
<button class="compact" onclick={duplicate} disabled={blocked || selected.length === 0}>
  {t('row.duplicate')}
</button>
{#if restorable}
  <button class="compact" onclick={() => edits.restore(selected)} disabled={blocked}>
    {t('row.restore')}
  </button>
{:else}
  <button
    class="compact"
    onclick={() => ondelete(selected)}
    disabled={blocked || selected.length === 0}
    title={selected.length === 0 ? t('row.selectHint') : ''}
  >
    {t('row.delete')}
  </button>
{/if}
