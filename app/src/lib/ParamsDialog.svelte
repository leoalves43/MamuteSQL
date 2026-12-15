<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { ParamValue } from './types';

  interface Props {
    names: string[];
    initial: Record<string, ParamValue>;
    onrun: (values: Record<string, ParamValue>) => void;
    oncancel: () => void;
  }
  let { names, initial, onrun, oncancel }: Props = $props();

  type Kind = ParamValue['kind'];
  interface Entry {
    kind: Kind;
    text: string;
  }

  const start = (name: string): Entry => {
    // svelte-ignore state_referenced_locally
    const previous = initial[name];
    return {
      kind: previous?.kind ?? 'text',
      text: previous && 'value' in previous ? previous.value : '',
    };
  };
  // The dialog is mounted per run, so reading `names` once is intended.
  // svelte-ignore state_referenced_locally
  let entries = $state<Record<string, Entry>>(
    Object.fromEntries(names.map((name) => [name, start(name)])),
  );

  function toValue(entry: Entry): ParamValue {
    return entry.kind === 'null' ? { kind: 'null' } : { kind: entry.kind, value: entry.text };
  }

  function run() {
    onrun(Object.fromEntries(names.map((name) => [name, toValue(entries[name] ?? start(name))])));
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('pr.title')}>
  <form
    class="dialog"
    onsubmit={(event) => {
      event.preventDefault();
      run();
    }}
  >
    <h2>{t('pr.title')}</h2>
    {#each names as name (name)}
      {@const entry = entries[name]}
      {#if entry}
        <div class="row">
          <label class="name" for="p-{name}">:{name}</label>
          <input id="p-{name}" bind:value={entry.text} disabled={entry.kind === 'null'} />
          <select bind:value={entry.kind} aria-label={t('pr.kindAria', { name })}>
            <option value="text">{t('pr.text')}</option>
            <option value="raw">{t('pr.expression')}</option>
            <option value="null">{t('pr.null')}</option>
          </select>
        </div>
      {/if}
    {/each}
    <div class="row end">
      <button type="button" onclick={oncancel}>{t('common.cancel')}</button>
      <button class="primary" type="submit">{t('common.run')}</button>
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
  }
  .dialog {
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-5);
    width: 460px;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }
  .row.end {
    justify-content: flex-end;
  }
  .name {
    width: 110px;
    font-family: var(--font-code);
    color: var(--text-muted);
  }
  select {
    width: 130px;
  }
</style>
