<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { defaultFavoriteName, type QueryBook } from './queryLog';

  interface Props {
    book: QueryBook;
    canOpen: boolean;
    onopen: (title: string, sql: string) => void;
    onfavorite: (name: string, sql: string) => void;
    onunfavorite: (id: string) => void;
    onclose: () => void;
  }
  let { book, canOpen, onopen, onfavorite, onunfavorite, onclose }: Props = $props();

  let view = $state<'history' | 'favorites'>('history');
  const stamp = (at: number) => new Date(at).toLocaleString();
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('hist.aria')}>
  <div class="dialog">
    <div class="row">
      <button class:active={view === 'history'} onclick={() => (view = 'history')}>
        {t('hist.history')}
      </button>
      <button class:active={view === 'favorites'} onclick={() => (view = 'favorites')}>
        {t('hist.favorites')}
      </button>
      <span class="grow"></span>
      <button onclick={onclose}>{t('common.close')}</button>
    </div>
    <ul>
      {#if view === 'history'}
        {#each book.log as entry (entry.at + entry.sql)}
          <li>
            <code>{entry.sql}</code>
            <span class="meta" class:failed={!entry.ok}>
              {stamp(entry.at)} · {entry.elapsedMs} ms{entry.ok ? '' : ` · ${t('hist.failed')}`}
            </span>
            <span class="actions">
              <button
                disabled={!canOpen}
                onclick={() => onopen(defaultFavoriteName(entry.sql), entry.sql)}
              >
                {t('common.open')}
              </button>
              <button onclick={() => onfavorite(defaultFavoriteName(entry.sql), entry.sql)}>
                ★
              </button>
            </span>
          </li>
        {:else}<li class="meta">{t('hist.empty')}</li>{/each}
      {:else}
        {#each book.favorites as favorite (favorite.id)}
          <li>
            <strong>{favorite.name}</strong>
            <code>{favorite.sql}</code>
            <span class="actions">
              <button disabled={!canOpen} onclick={() => onopen(favorite.name, favorite.sql)}>
                {t('common.open')}
              </button>
              <button onclick={() => onunfavorite(favorite.id)}>{t('common.remove')}</button>
            </span>
          </li>
        {:else}<li class="meta">{t('hist.noFavorites')}</li>{/each}
      {/if}
    </ul>
  </div>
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
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    width: min(720px, 90vw);
    max-height: 80vh;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
  .grow {
    flex: 1;
  }
  .active {
    color: var(--accent-primary);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    overflow: auto;
  }
  li {
    display: grid;
    gap: var(--space-1);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--border-subtle);
  }
  code {
    font-family: var(--font-code);
    white-space: pre-wrap;
    max-height: 4.5em;
    overflow: hidden;
  }
  .meta {
    color: var(--text-muted);
  }
  .failed {
    color: var(--danger);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
  }
</style>
