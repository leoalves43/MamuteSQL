<script lang="ts">
  import { untrack } from 'svelte';
  import ColumnDialogShell from './ColumnDialogShell.svelte';
  import { t } from './i18n/index.svelte';
  import { COMMON_TYPES, ColumnForm, type ColumnBackend } from './columnForm.svelte';
  import type { ColumnDef } from './types';

  interface Props {
    backend: ColumnBackend;
    schema: string;
    table: string;
    /** Null adds a column; otherwise this one is changed. */
    current: ColumnDef | null;
    production: boolean;
    ondone: () => void;
    oncancel: () => void;
  }
  let { backend, schema, table, current, production, ondone, oncancel }: Props = $props();

  const form = untrack(() => new ColumnForm(backend, table, production, current));
  const title = $derived(
    current
      ? t('cc.changeTitle', { column: current.name })
      : t('nc.title', { table: `${schema}.${table}` }),
  );
  const fixedDefault = !!(form.current?.identity || form.current?.generated);
  const typeChanged = $derived(!!current && form.typeName.trim() !== current.type_name);

  // Typing must not query the server on every key.
  $effect(() => {
    JSON.stringify(form.change());
    const timer = setTimeout(() => untrack(() => void form.refresh()), 250);
    return () => clearTimeout(timer);
  });

  async function run() {
    if (await form.run()) ondone();
  }
</script>

<ColumnDialogShell
  {title}
  runLabel={current ? t('cc.apply') : t('nc.add')}
  canRun={form.canRun}
  busy={form.busy}
  error={form.error}
  onrun={() => void run()}
  {oncancel}
>
  <label>{t('nc.name')} <input bind:value={form.name} /></label>
  <label>{t('nc.type')} <input bind:value={form.typeName} list="column-types" /></label>
  <datalist id="column-types">
    {#each COMMON_TYPES as type (type)}<option value={type}></option>{/each}
  </datalist>
  <label>{t('nc.default')} <input bind:value={form.defaultValue} disabled={fixedDefault} /></label>
  {#if fixedDefault}<p class="muted">{t('cc.generated')}</p>{/if}
  <label class="check">
    <input type="checkbox" bind:checked={form.nullable} disabled={!!form.current?.identity} />
    {t('nc.nullable')}
  </label>
  {#if !current && form.defaultValue.trim()}<p class="muted">{t('nc.defaultWarning')}</p>{/if}
  {#if typeChanged}<p class="muted">{t('cc.typeWarning')}</p>{/if}
  {#if form.script?.sql}
    <span class="muted">{t('nc.sql')}</span>
    <pre>{form.script.sql}</pre>
  {:else if form.script}
    <p class="muted">{t('cc.noChange')}</p>
  {/if}
  {#if form.confirmWith !== null}
    <label>{t('cc.confirm', { name: form.confirmWith })} <input bind:value={form.typed} /></label>
  {/if}
</ColumnDialogShell>

<style>
  label.check {
    flex-direction: row;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-primary);
  }
  .check input {
    width: auto;
  }
</style>
