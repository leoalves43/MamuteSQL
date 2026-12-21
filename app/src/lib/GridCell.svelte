<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { Cell } from './gridView';

  interface Props {
    value: Cell;
    width: number;
    dirty: boolean;
    /** Shown instead of the value: what an untouched cell of a new row will get. */
    placeholder?: string | null;
    editing: boolean;
    onopen: () => void;
    oncommit: (value: Cell) => void;
    oncancel: () => void;
    onview: () => void;
  }
  let {
    value,
    width,
    dirty,
    placeholder = null,
    editing,
    onopen,
    oncommit,
    oncancel,
    onview,
  }: Props = $props();

  let typed: string | null = null;
  // Removing the focused editor fires blur again: only the first way out may count.
  let live = false;

  function finish(action: () => void) {
    if (!live) return;
    live = false;
    action();
  }

  // A textarea, not an input: an input silently drops the line breaks of the value.
  function focus(node: HTMLTextAreaElement) {
    typed = null;
    live = true;
    node.value = value ?? '';
    node.focus();
    node.select();
  }

  function commit() {
    // Untouched text keeps the value as it is, so opening a NULL does not turn it into ''.
    const text = typed;
    if (text === null) return finish(oncancel);
    // The browser turns CRLF into LF while editing; give it back.
    finish(() => oncommit(value?.includes('\r\n') ? text.replace(/\n/g, '\r\n') : text));
  }

  function onKey(event: KeyboardEvent) {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      commit();
    } else if (event.key === 'Escape') {
      event.preventDefault();
      finish(oncancel);
    }
  }
</script>

{#if editing}
  <span class="cell editing" style:width="{width}px">
    <textarea
      use:focus
      rows="1"
      spellcheck="false"
      aria-label={t('edit.value')}
      oninput={(event) => (typed = event.currentTarget.value)}
      onkeydown={onKey}
      onblur={commit}></textarea>
    <!-- mousedown is cancelled so these clicks do not blur (and commit) the editor first -->
    <button
      onmousedown={(event) => event.preventDefault()}
      onclick={() => finish(() => oncommit(null))}
    >
      NULL
    </button>
    <button onmousedown={(event) => event.preventDefault()} onclick={() => finish(onview)}>
      {t('edit.view')}
    </button>
  </span>
{:else}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <span
    class="cell"
    class:null={placeholder !== null || value === null}
    class:dirty
    style:width="{width}px"
    ondblclick={onopen}
  >
    {placeholder ?? value ?? 'NULL'}
  </span>
{/if}

<style>
  .cell {
    flex: none;
    box-sizing: border-box;
    padding: 0 var(--space-2);
    line-height: var(--row-height);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: pre;
    border-right: 1px solid var(--border-subtle);
  }
  .null {
    color: var(--text-muted);
    font-style: italic;
  }
  .dirty {
    background: var(--cor-destaque-fundo);
    box-shadow: inset 0 0 0 1px var(--cor-acao);
  }
  .editing {
    display: flex;
    gap: var(--space-1);
    padding: 0;
  }
  textarea {
    flex: 1;
    min-width: 0;
    height: var(--row-height);
    resize: none;
    overflow: hidden;
    font: inherit;
    color: var(--cor-texto);
    background: var(--cor-superficie);
    border: 1px solid var(--cor-destaque);
    padding: 0 var(--space-1);
  }
  button {
    padding: 0 var(--space-1);
    font-size: var(--size-small);
    line-height: 1;
  }
</style>
