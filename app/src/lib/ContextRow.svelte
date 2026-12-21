<script lang="ts">
  import type { Snippet } from 'svelte';
  import DropdownMenu from './DropdownMenu.svelte';
  import type { MenuEntry } from './menu';

  interface Props {
    entries: MenuEntry[];
    ariaLabel: string;
    children: Snippet;
  }
  let { entries, ariaLabel, children }: Props = $props();

  let menu: DropdownMenu | undefined = $state();

  function onContextMenu(event: MouseEvent) {
    event.preventDefault();
    menu?.showAt(event.clientX, event.clientY);
  }
</script>

<div class="context-row" role="presentation" oncontextmenu={onContextMenu}>
  {@render children()}
  <span class="more">
    <DropdownMenu bind:this={menu} {entries} {ariaLabel} align="end" variant="ghost">
      ⋯
    </DropdownMenu>
  </span>
</div>

<style>
  .context-row {
    display: flex;
    align-items: center;
  }
  .context-row > :global(:first-child) {
    flex: 1;
    min-width: 0;
  }
  .more {
    visibility: hidden;
  }
  .context-row:hover .more,
  .context-row:focus-within .more {
    visibility: visible;
  }
</style>
