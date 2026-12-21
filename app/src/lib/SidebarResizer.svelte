<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { clampWidth, DEFAULT_WIDTH, saveWidth } from './sidebarWidth';

  interface Props {
    width: number;
  }
  let { width = $bindable() }: Props = $props();

  const KEY_STEP = 16;
  let dragging = $state(false);

  function resize(to: number) {
    width = clampWidth(to, window.innerWidth);
    saveWidth(localStorage, width);
  }

  function startDrag(event: PointerEvent) {
    event.preventDefault();
    dragging = true;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  }

  // A release can get lost (outside the window); no button held means the drag is over.
  function onMove(event: PointerEvent) {
    if (event.buttons === 0) dragging = false;
    if (dragging) resize(event.clientX);
  }

  function onKey(event: KeyboardEvent) {
    const steps: Record<string, number> = { ArrowLeft: -KEY_STEP, ArrowRight: KEY_STEP };
    const step = steps[event.key];
    if (!step) return;
    event.preventDefault();
    resize(width + step);
  }
</script>

<!-- The sidebar starts at the window's left edge, so the pointer's x is the width. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="resizer"
  class:dragging
  role="separator"
  aria-orientation="vertical"
  aria-label={t('app.resizeSidebar')}
  aria-valuenow={width}
  title={t('app.resizeSidebar')}
  tabindex="0"
  onpointerdown={startDrag}
  onpointermove={onMove}
  onpointerup={() => (dragging = false)}
  onlostpointercapture={() => (dragging = false)}
  ondblclick={() => resize(DEFAULT_WIDTH)}
  onkeydown={onKey}
></div>

<style>
  .resizer {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
    width: 4px;
    cursor: col-resize;
    touch-action: none;
  }
  .resizer:hover,
  .resizer:focus-visible,
  .dragging {
    background: var(--cor-destaque);
  }
</style>
