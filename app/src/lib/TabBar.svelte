<script lang="ts">
  import DropdownMenu from './DropdownMenu.svelte';
  import { t } from './i18n/index.svelte';
  import { keyLabel } from './keymap';
  import type { MenuEntry } from './menu';
  import { NEW_QUERY_KEY } from './newTabShortcut';
  import type { QueryTab } from './tabs';
  import type { Environment } from './types';

  interface Props {
    tabs: QueryTab[];
    activeId: string | null;
    environmentOf: (tab: QueryTab) => Environment | undefined;
    onactivate: (id: string) => void;
    onclose: (id: string) => void;
    onmove: (id: string, toIndex: number) => void;
    /** Server and database of a tab, shown on hover: a renamed tab no longer says it. */
    originOf: (tab: QueryTab) => string;
    /** A new query on the database of `from`, else of the active tab. */
    onnew: (from?: QueryTab) => void;
    onrename: (id: string, title: string) => void;
    oncloseall: (of: QueryTab) => void;
  }
  let {
    tabs,
    activeId,
    environmentOf,
    onactivate,
    onclose,
    onmove,
    originOf,
    onnew,
    onrename,
    oncloseall,
  }: Props = $props();

  const newLabel = $derived(t('tab.newHint', { key: keyLabel(NEW_QUERY_KEY) }));
  let renamingId = $state<string | null>(null);
  let menu: DropdownMenu | undefined = $state();
  let menuTab = $state<QueryTab>();

  const item = (id: string, label: string, onselect: () => void): MenuEntry => ({
    kind: 'item',
    id,
    label,
    onselect,
  });

  function entriesFor(tab: QueryTab): MenuEntry[] {
    const close = item('close', t('common.close'), () => onclose(tab.id));
    const create = item('new', newLabel, () => onnew(tab));
    if (tab.table) return [create, close];
    return [
      create,
      item('rename', t('tab.rename'), () => (renamingId = tab.id)),
      { kind: 'separator' },
      close,
      item('close-all', t('tab.closeAll'), () => oncloseall(tab)),
    ];
  }

  function openMenu(event: MouseEvent, tab: QueryTab) {
    event.preventDefault();
    menuTab = tab;
    menu?.showAt(event.clientX, event.clientY);
  }

  function finishRename(input: HTMLInputElement) {
    if (renamingId) onrename(renamingId, input.value);
    renamingId = null;
  }

  function onRenameKey(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    event.stopPropagation();
    if (event.key === 'Enter') finishRename(event.currentTarget);
    else if (event.key === 'Escape') renamingId = null;
  }

  function selectAll(input: HTMLInputElement) {
    // The menu that asked for the rename takes the focus back first.
    queueMicrotask(() => input.select());
  }

  function keepVisible(node: HTMLElement, active: boolean) {
    const show = (now: boolean) => now && node.scrollIntoView?.({ inline: 'nearest' });
    show(active);
    return { update: show };
  }

  let draggingId = $state<string | null>(null);

  function dropOn(targetIndex: number) {
    if (draggingId) onmove(draggingId, targetIndex);
    draggingId = null;
  }
</script>

<div class="strip">
  <div class="bar" role="tablist">
    {#each tabs as tab, index (tab.id)}
      <div
        class="tab"
        class:active={tab.id === activeId}
        class:dragging={tab.id === draggingId}
        role="tab"
        tabindex="0"
        aria-selected={tab.id === activeId}
        draggable={renamingId !== tab.id}
        use:keepVisible={tab.id === activeId}
        oncontextmenu={(event) => openMenu(event, tab)}
        ondblclick={() => !tab.table && (renamingId = tab.id)}
        ondragstart={() => (draggingId = tab.id)}
        ondragend={() => (draggingId = null)}
        ondragover={(event) => event.preventDefault()}
        ondrop={() => dropOn(index)}
        onclick={() => onactivate(tab.id)}
        onkeydown={(event) => event.key === 'Enter' && onactivate(tab.id)}
        onauxclick={(event) => event.button === 1 && onclose(tab.id)}
      >
        <span class="dot {environmentOf(tab) ?? 'none'}" title={environmentOf(tab)}></span>
        {#if renamingId === tab.id}
          <input
            class="title"
            aria-label={t('tab.rename')}
            value={tab.title}
            use:selectAll
            onkeydown={onRenameKey}
            onblur={(event) => renamingId && finishRename(event.currentTarget)}
          />
        {:else}
          <span class="title" title="{tab.title}\n{originOf(tab)}">{tab.title}</span>
        {/if}
        <button
          class="close"
          aria-label={t('tab.close', { title: tab.title })}
          onclick={(event) => {
            event.stopPropagation();
            onclose(tab.id);
          }}
        >
          ×
        </button>
      </div>
    {/each}
  </div>
  <button class="new" title={newLabel} onclick={() => onnew()}>+ {t('tab.new')}</button>
</div>
<DropdownMenu
  bind:this={menu}
  entries={menuTab ? entriesFor(menuTab) : []}
  ariaLabel={t('tab.menu')}
  variant="hidden"
>
  {t('tab.menu')}
</DropdownMenu>

<style>
  .strip {
    display: flex;
    background: var(--bg-raised);
    border-bottom: 1px solid var(--border-subtle);
  }
  .bar {
    display: flex;
    min-width: 0;
    overflow-x: auto;
  }
  .new {
    flex: none;
    border: 0;
    background: none;
    padding: var(--space-2) var(--space-3);
    color: var(--text-muted);
    white-space: nowrap;
  }
  .new:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }
  input.title {
    min-width: 0;
    width: 100%;
    padding: 0 var(--space-1);
  }
  .tab {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    min-width: 120px;
    max-width: 220px;
    cursor: pointer;
    border-right: 1px solid var(--border-subtle);
    color: var(--text-muted);
  }
  .tab.active {
    background: var(--bg-base);
    color: var(--text-primary);
    box-shadow: inset 0 -2px 0 var(--accent-primary);
  }
  .tab.dragging {
    opacity: 0.4;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex: none;
  }
  .dot.none {
    display: none;
  }
  .dot.dev {
    background: var(--env-dev);
  }
  .dot.staging {
    background: var(--env-staging);
  }
  .dot.prod {
    background: var(--env-prod);
  }
  .title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .close {
    border: 0;
    background: none;
    padding: 0 var(--space-1);
    color: var(--text-muted);
  }
  .close:hover {
    color: var(--danger);
  }
</style>
