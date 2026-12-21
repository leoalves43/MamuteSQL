<script lang="ts">
  import { untrack } from 'svelte';
  import ColumnDialogShell from './ColumnDialogShell.svelte';
  import { t } from './i18n/index.svelte';
  import { DropColumnForm, type ColumnBackend } from './columnForm.svelte';

  interface Props {
    backend: ColumnBackend;
    column: string;
    ondone: () => void;
    oncancel: () => void;
  }
  let { backend, column, ondone, oncancel }: Props = $props();

  const form = untrack(() => new DropColumnForm(backend, column));
  void form.load();

  async function run() {
    if (await form.run()) ondone();
  }
</script>

<ColumnDialogShell
  title={t('cc.dropTitle', { column: form.column })}
  runLabel={t('cc.dropRun')}
  canRun={form.canRun}
  busy={form.busy}
  error={form.error}
  danger
  onrun={() => void run()}
  {oncancel}
>
  <p>{t('cc.dataLost')}</p>
  {#if form.dependents && form.dependents.length > 0}
    <p>{t('cc.goes')}</p>
    <pre>{form.dependents.map((item) => `${item.name}: ${item.definition}`).join('\n')}</pre>
  {:else if form.dependents}
    <p class="muted">{t('cc.goesNone')}</p>
  {/if}
  {#if form.script}
    <span class="muted">{t('nc.sql')}</span>
    <pre>{form.script.sql}</pre>
  {/if}
  <label>{t('cc.confirm', { name: form.column })} <input bind:value={form.typed} /></label>
</ColumnDialogShell>
