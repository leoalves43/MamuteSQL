<script lang="ts">
  import type { CopyForm } from './copy.svelte';
  import { t } from './i18n/index.svelte';

  interface Props {
    form: CopyForm;
  }
  let { form }: Props = $props();

  const conflicts = $derived(
    new Set((form.preview?.tables ?? []).filter((table) => table.conflict).map((t) => t.source)),
  );
</script>

<div class="bar">
  <input
    type="search"
    placeholder={t('cp.find')}
    aria-label={t('cp.findAria')}
    bind:value={form.filter}
  />
  <button onclick={() => form.toggleVisible()}>{t('cp.all')}</button>
</div>
<ul>
  {#each form.visible as table (table)}
    <li>
      <label class="line">
        <input
          type="checkbox"
          checked={form.ticked.includes(table)}
          onchange={() => form.toggle(table)}
        />
        <span class="name">{table}</span>
      </label>
      {#if form.ticked.includes(table)}
        <input
          class="copy-name"
          aria-label={t('cp.copyName')}
          title={t('cp.copyName')}
          value={form.targetName(table)}
          oninput={(event) => form.rename(table, event.currentTarget.value)}
        />
      {/if}
      {#if conflicts.has(table)}<span class="exists" role="status">{t('cp.exists')}</span>{/if}
    </li>
  {/each}
</ul>

<style>
  .bar {
    display: flex;
    gap: var(--space-2);
  }
  .bar input {
    flex: 1;
  }
  ul {
    list-style: none;
    margin: var(--space-2) 0 0;
    padding: 0;
    overflow: auto;
    max-height: 16em;
    flex-shrink: 0;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    border-bottom: 1px solid var(--border-subtle);
    min-height: var(--row-height);
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex: 1;
  }
  .copy-name {
    flex: 0 0 45%;
    box-sizing: border-box;
  }
  .name,
  .copy-name {
    font-family: var(--font-code);
  }
  .exists {
    flex-basis: 100%;
    color: var(--danger);
    font-size: var(--size-small);
  }
</style>
