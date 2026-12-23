<script lang="ts">
  import type { Snippet } from 'svelte';
  import { nextEnabled, placeMenu, type MenuEntry } from './menu';

  interface Props {
    entries: MenuEntry[];
    ariaLabel: string;
    align?: 'start' | 'end';
    /** `ghost` is a borderless icon-style trigger; `button` looks like a regular button; `hidden`
     * shows none, for a menu opened only with `showAt`. */
    variant?: 'ghost' | 'button' | 'hidden';
    disabled?: boolean;
    children: Snippet;
  }
  let {
    entries,
    ariaLabel,
    align = 'start',
    variant = 'button',
    disabled = false,
    children,
  }: Props = $props();

  let open = $state(false);
  let trigger: HTMLButtonElement | undefined = $state();
  let panel: HTMLDivElement | undefined = $state();
  let position = $state({ left: 0, top: 0 });
  let focused = $state(-1);
  /** Where a right-click opened the menu; null when the trigger did. */
  let point: { x: number; y: number } | null = null;

  function reposition() {
    if (!trigger || !panel) return;
    const size = { width: panel.offsetWidth, height: panel.offsetHeight };
    const viewport = { width: window.innerWidth, height: window.innerHeight };
    const at = point && { left: point.x, right: point.x, top: point.y, bottom: point.y };
    const anchor = at ?? trigger.getBoundingClientRect();
    position = placeMenu(anchor, size, viewport, point ? 'start' : align);
  }

  async function show() {
    open = true;
    focused = -1;
    await Promise.resolve();
    reposition();
    panel?.focus();
  }

  /** Opens the menu at the pointer, e.g. `menu.showAt(event.clientX, event.clientY)`. */
  export function showAt(x: number, y: number) {
    point = { x, y };
    void show();
  }

  function hide(returnFocus: boolean) {
    open = false;
    point = null;
    if (returnFocus) trigger?.focus();
  }

  function choose(entry: MenuEntry) {
    if (entry.kind !== 'item' || entry.disabled) return;
    hide(true);
    entry.onselect();
  }

  function onKey(event: KeyboardEvent) {
    const steps: Record<string, 1 | -1> = { ArrowDown: 1, ArrowUp: -1 };
    const step = steps[event.key];
    if (step) {
      event.preventDefault();
      focused = nextEnabled(entries, focused, step);
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      const entry = entries[focused];
      if (entry) choose(entry);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      hide(true);
    } else if (event.key === 'Tab') {
      hide(false);
    }
  }

  function onOutside(event: PointerEvent) {
    const target = event.target as Node;
    if (open && !panel?.contains(target) && !trigger?.contains(target)) hide(false);
  }
</script>

<svelte:window onpointerdown={onOutside} onresize={() => open && hide(false)} />

<button
  bind:this={trigger}
  class={['trigger', variant]}
  aria-haspopup="menu"
  aria-expanded={open}
  aria-label={ariaLabel}
  {disabled}
  onclick={() => (open ? hide(false) : show())}
>
  {@render children()}
</button>

{#if open}
  <div
    bind:this={panel}
    class="menu"
    role="menu"
    tabindex="-1"
    aria-label={ariaLabel}
    style:left="{position.left}px"
    style:top="{position.top}px"
    onkeydown={onKey}
  >
    {#each entries as entry, index (index)}
      {#if entry.kind === 'separator'}
        <div class="separator" role="separator"></div>
      {:else if entry.kind === 'heading'}
        <div class="heading" role="presentation">{entry.label}</div>
      {:else}
        <button
          class="entry"
          class:focused={focused === index}
          class:danger={entry.danger}
          role={entry.checked === undefined ? 'menuitem' : 'menuitemradio'}
          aria-checked={entry.checked}
          disabled={entry.disabled}
          title={entry.disabled ? entry.hint : undefined}
          tabindex="-1"
          onclick={() => choose(entry)}
          onpointerenter={() => (focused = index)}
        >
          <span class="mark" aria-hidden="true">{entry.checked ? '✓' : ''}</span>
          {entry.label}
        </button>
      {/if}
    {/each}
  </div>
{/if}

<style>
  .trigger.hidden {
    display: none;
  }
  .trigger.ghost {
    border-color: transparent;
    background: none;
    padding: var(--space-1) var(--space-2);
    color: var(--cor-texto-secundario);
  }
  .trigger.ghost:hover:not(:disabled),
  .trigger[aria-expanded='true'] {
    background: var(--bg-hover);
    color: var(--cor-texto);
  }
  .menu {
    position: fixed;
    z-index: 10;
    min-width: 14rem;
    max-width: 22rem;
    max-height: 70vh;
    overflow: auto;
    padding: var(--space-1);
    background: var(--cor-superficie);
    color: var(--cor-texto);
    border: 1px solid var(--cor-controle);
    border-radius: var(--radius-md);
    box-shadow: var(--sombra);
    outline: none;
  }
  .entry {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    color: var(--cor-texto);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    white-space: nowrap;
  }
  .entry:hover:not(:disabled),
  .entry.focused:not(:disabled) {
    background: var(--cor-destaque-fundo);
  }
  .entry:disabled {
    color: var(--cor-texto-suave);
  }
  .entry.danger {
    color: var(--cor-erro);
  }
  .mark {
    width: 1em;
    color: var(--cor-destaque);
  }
  .heading {
    padding: var(--space-2) var(--space-3) var(--space-1);
    color: var(--cor-texto-suave);
    font-size: var(--size-small);
  }
  .separator {
    height: 1px;
    margin: var(--space-1) 0;
    background: var(--cor-borda);
  }
</style>
