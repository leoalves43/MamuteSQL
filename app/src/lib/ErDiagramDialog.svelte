<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import { api } from './api';
  import { ErView } from './er.svelte';
  import { targetId } from './erFilter';
  import ErTableBox from './ErTableBox.svelte';
  import { copySvgAsImage, diagramBounds, diagramSvg, themeColors } from './erExport';
  import { linkPath, type PlacedBox } from './erLayout';
  import { t } from './i18n/index.svelte';
  import type { ServerEntry } from './types';

  interface Props {
    server: ServerEntry;
    database: string;
    schema: string;
    onopentable: (schema: string, name: string) => void;
    onclose: () => void;
  }
  let { server, database, schema, onopentable, onclose }: Props = $props();

  const er = untrack(() => new ErView({ load: () => api.erDiagram(server.id, database, schema) }));
  let canvas = $state<SVGSVGElement | null>(null);
  /** Result of the last export, shown beside the buttons. */
  let note = $state('');
  let drag: { id: string | null; x: number; y: number } | null = null;

  const byId = $derived(new Map(er.placed.map((box) => [box.id, box])));
  const infoOf = $derived(new Map(er.graph.boxes.map((box) => [box.id, box])));

  const size = () => ({ width: canvas?.clientWidth ?? 800, height: canvas?.clientHeight ?? 500 });
  const middle = () => ({ x: size().width / 2, y: size().height / 2 });

  function start(event: PointerEvent, id: string | null) {
    event.stopPropagation();
    drag = { id, x: event.clientX, y: event.clientY };
    canvas?.setPointerCapture(event.pointerId);
  }

  function move(event: PointerEvent) {
    if (!drag) return;
    const dx = event.clientX - drag.x;
    const dy = event.clientY - drag.y;
    drag = { ...drag, x: event.clientX, y: event.clientY };
    if (drag.id) er.moveBox(drag.id, dx, dy);
    else er.pan(dx, dy);
  }

  function wheel(event: WheelEvent) {
    event.preventDefault();
    const rect = canvas?.getBoundingClientRect();
    const anchor = { x: event.clientX - (rect?.left ?? 0), y: event.clientY - (rect?.top ?? 0) };
    er.zoom(event.deltaY < 0 ? 1.15 : 1 / 1.15, anchor);
  }

  function path(from: string, to: string): string {
    const a: PlacedBox | undefined = byId.get(from);
    const b: PlacedBox | undefined = byId.get(to);
    return a && b ? linkPath(a, b) : '';
  }

  const exported = () =>
    diagramSvg(
      er.placed,
      infoOf,
      er.graph.edges,
      themeColors(getComputedStyle(document.documentElement)),
    );

  async function saveSvg() {
    const path = await api.pickSavePath(`${schema}.svg`, 'svg');
    if (!path) return;
    await api.writeSettingsFile(path, exported());
    note = t('er.saved', { file: path });
  }

  async function copyImage() {
    try {
      const bounds = diagramBounds(er.placed);
      await copySvgAsImage(exported(), bounds);
      note = t('er.copied');
    } catch (failure) {
      note = t('er.copyFailed', { reason: String(failure) });
    }
  }

  // A new set of boxes (first load, filter, "draw all") is shown whole.
  $effect(() => {
    if (er.graph.boxes.length === 0) return;
    void tick().then(() => untrack(() => er.fit(size())));
  });

  // Not a Svelte handler: a wheel listener has to be non-passive to stop the page scrolling.
  $effect(() => {
    canvas?.addEventListener('wheel', wheel, { passive: false });
    return () => canvas?.removeEventListener('wheel', wheel);
  });

  onMount(() => void er.load());
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('er.title', { schema })}>
  <div class="dialog">
    <div class="bar">
      <h2>{t('er.title', { schema })}</h2>
      <input
        type="search"
        bind:value={er.filter}
        placeholder={t('er.filter')}
        aria-label={t('er.filterAria')}
      />
      <button onclick={() => er.zoom(1.25, middle())} aria-label={t('er.zoomIn')}>+</button>
      <button onclick={() => er.zoom(0.8, middle())} aria-label={t('er.zoomOut')}>−</button>
      <button onclick={() => er.fit(size())}>{t('er.fit')}</button>
      <button disabled={er.placed.length === 0} onclick={() => void saveSvg()}>
        {t('er.saveSvg')}
      </button>
      <button disabled={er.placed.length === 0} onclick={() => void copyImage()}>
        {t('er.copyImage')}
      </button>
      <span class="grow"></span>
      <button onclick={onclose}>{t('common.close')}</button>
    </div>
    <div class="stage">
      {#if er.error}
        <p class="error" role="alert">{er.error}</p>
      {:else if er.loading || !er.diagram}
        <p class="muted">{t('er.loading')}</p>
      {:else if er.tableCount === 0}
        <p class="muted">{t('er.empty')}</p>
      {:else if er.tooBig}
        <div class="prompt">
          <p>{t('er.big', { count: er.tableCount })}</p>
          <p class="muted">{t('er.bigHint')}</p>
          <button class="primary" onclick={() => (er.confirmed = true)}>{t('er.drawAll')}</button>
        </div>
      {:else if er.graph.boxes.length === 0}
        <p class="muted">{t('er.noMatch')}</p>
      {/if}
      <svg
        bind:this={canvas}
        class="canvas"
        role="img"
        aria-label={t('er.title', { schema })}
        onpointerdown={(event) => start(event, null)}
        onpointermove={move}
        onpointerup={() => (drag = null)}
      >
        <defs>
          <marker
            id="er-arrow"
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="8"
            markerHeight="8"
            orient="auto"
          >
            <path d="M 0 0 L 10 5 L 0 10 z" class="arrow" />
          </marker>
        </defs>
        <g transform="translate({er.viewport.x} {er.viewport.y}) scale({er.viewport.scale})">
          {#each er.graph.links as link (link.from_table + link.name)}
            {@const target = infoOf.get(targetId(link, er.diagram?.schema ?? schema))}
            {#if target}
              <path class="link" d={path(link.from_table, target.id)} marker-end="url(#er-arrow)">
                <title>
                  {link.name}: {link.from_columns.join(', ')} → {link.to_columns.join(', ')}
                </title>
              </path>
            {/if}
          {/each}
          {#each er.placed as box (box.id)}
            {@const info = infoOf.get(box.id)}
            {#if info}
              <ErTableBox
                placed={box}
                {info}
                onpointerdown={(event) => start(event, box.id)}
                onopen={() => onopentable(info.schema, info.table)}
              />
            {/if}
          {/each}
        </g>
      </svg>
    </div>
    <p class="muted hint">{note || t('er.hint')}</p>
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
    gap: var(--space-2);
    padding: var(--space-3);
    width: 96vw;
    height: 92vh;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  h2 {
    margin: 0;
    font-size: 1rem;
    white-space: nowrap;
  }
  .bar button {
    white-space: nowrap;
  }
  .grow {
    flex: 1;
  }
  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
    background: var(--bg-base);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }
  .canvas {
    width: 100%;
    height: 100%;
    touch-action: none;
    cursor: grab;
  }
  .stage > p,
  .prompt {
    position: absolute;
    top: var(--space-4);
    left: var(--space-4);
    margin: 0;
    z-index: 1;
  }
  .prompt {
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    padding: var(--space-3);
  }
  .link {
    fill: none;
    stroke: var(--cor-controle);
    stroke-width: 1.4;
  }
  .arrow {
    fill: var(--cor-controle);
  }
  .muted {
    color: var(--text-muted);
  }
  .hint {
    margin: 0;
    font-size: var(--size-small);
  }
  .error {
    color: var(--danger);
  }
</style>
