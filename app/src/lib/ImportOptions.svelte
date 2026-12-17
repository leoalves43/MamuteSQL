<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { ImportSession } from './importSession.svelte';
  import type { ImportRequest } from './types';

  interface Props {
    session: ImportSession;
  }
  let { session }: Props = $props();

  let request = $derived(session.request);
  let preview = $derived(session.preview);
  const value = (event: Event) => (event.currentTarget as HTMLInputElement).value;
</script>

<fieldset class="options" disabled={!!session.running}>
  {#if preview && preview.sheets.length > 0}
    <label>
      {t('im.sheet')}
      <select
        value={request.sheet ?? preview.sheets[0]}
        onchange={(event) => session.setFile({ sheet: value(event) })}
      >
        {#each preview.sheets as sheet (sheet)}<option value={sheet}>{sheet}</option>{/each}
      </select>
    </label>
  {:else}
    <label>
      {t('ex.delimiter')}
      <select
        value={request.delimiter ?? preview?.delimiter ?? ';'}
        onchange={(event) => session.setFile({ delimiter: value(event) })}
      >
        <option value=";">{t('ex.semicolon')}</option>
        <option value=",">{t('ex.comma')}</option>
        <option value={'\t'}>{t('ex.tab')}</option>
        <option value="|">|</option>
      </select>
    </label>
    <label>
      {t('im.quote')}
      <select
        value={request.quote ?? '"'}
        onchange={(event) => session.setFile({ quote: value(event) })}
      >
        <option value={'"'}>"</option>
        <option value="'">'</option>
      </select>
    </label>
    <label>
      {t('im.encoding')}
      <select
        value={request.encoding ?? preview?.encoding ?? 'utf8'}
        onchange={(event) =>
          session.setFile({ encoding: value(event) as ImportRequest['encoding'] })}
      >
        <option value="utf8">UTF-8</option>
        <option value="windows1252">Windows-1252</option>
      </select>
    </label>
  {/if}
  <label class="check">
    <input
      type="checkbox"
      checked={request.has_header}
      onchange={(event) => session.setFile({ has_header: event.currentTarget.checked })}
    />
    {t('im.header')}
  </label>
  <label>
    {t('im.skip')}
    <input
      type="number"
      min="0"
      value={request.skip_lines}
      onchange={(event) => session.setFile({ skip_lines: Math.max(0, Number(value(event)) || 0) })}
    />
  </label>
  <label>
    {t('im.dates')}
    <select
      value={request.format.date_order}
      onchange={(event) =>
        session.setFormat({
          date_order: value(event) as ImportRequest['format']['date_order'],
        })}
    >
      <option value="day_month_year">dd/mm/aaaa</option>
      <option value="iso">aaaa-mm-dd</option>
    </select>
  </label>
  <label>
    {t('im.decimal')}
    <select
      value={request.format.decimal}
      onchange={(event) => session.setFormat({ decimal: value(event) })}
    >
      <option value=",">,</option>
      <option value=".">.</option>
    </select>
  </label>
  <label>
    {t('im.null')}
    <input
      value={request.format.null_text}
      onchange={(event) => session.setFormat({ null_text: value(event) })}
    />
  </label>
</fieldset>

<style>
  .options {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    align-items: end;
    border: 0;
    margin: 0;
    padding: 0;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-muted);
  }
  input[type='number'],
  input:not([type]) {
    width: 8rem;
  }
  .check {
    flex-direction: row;
    align-items: center;
  }
</style>
