<script lang="ts">
  import { t } from './i18n/index.svelte';

  interface Props {
    column: string;
    width: number;
    onresize: (width: number) => void;
    onfit: () => void;
  }
  let { column, width, onresize, onfit }: Props = $props();

  function drag(event: PointerEvent) {
    const grip = event.currentTarget as HTMLElement;
    const [startX, startWidth] = [event.clientX, width];
    const move = (next: PointerEvent) => onresize(startWidth + next.clientX - startX);
    const stop = () => grip.removeEventListener('pointermove', move);
    event.preventDefault();
    grip.setPointerCapture(event.pointerId);
    grip.addEventListener('pointermove', move);
    grip.addEventListener('pointerup', stop, { once: true });
    grip.addEventListener('pointercancel', stop, { once: true });
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="grip" title={t('grid.resize', { column })} onpointerdown={drag} ondblclick={onfit}
></span>

<style>
  .grip {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    width: var(--space-2);
    cursor: col-resize;
    touch-action: none;
  }
  .grip:hover {
    background: var(--cor-destaque);
  }
</style>
