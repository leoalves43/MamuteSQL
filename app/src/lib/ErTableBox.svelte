<script lang="ts">
  import type { DiagramBox } from './erFilter';
  import {
    HEADER_HEIGHT,
    NAME_MAX,
    ROW_HEIGHT,
    TYPE_MAX,
    truncate,
    type PlacedBox,
  } from './erLayout';
  import { t } from './i18n/index.svelte';

  interface Props {
    placed: PlacedBox;
    info: DiagramBox;
    onpointerdown: (event: PointerEvent) => void;
    onopen: () => void;
  }
  let { placed, info, onpointerdown, onopen }: Props = $props();
</script>

<g
  class="box"
  class:external={info.external}
  transform="translate({placed.x} {placed.y})"
  role="group"
  aria-label={info.title}
  {onpointerdown}
  ondblclick={onopen}
>
  <title>{info.external ? t('er.otherSchema', { schema: info.schema }) : info.title}</title>
  <rect class="body" width={placed.width} height={placed.height} rx="6" />
  <rect class="header" width={placed.width} height={HEADER_HEIGHT} rx="6" />
  <text class="title" x="10" y={HEADER_HEIGHT / 2 + 4}>{truncate(info.title, 26)}</text>
  {#each info.columns as column, row (column.name)}
    {@const y = HEADER_HEIGHT + row * ROW_HEIGHT + 15}
    <g>
      <title>{column.name} {column.type_name}</title>
      {#if column.primary_key}<text class="key primary" x="6" {y}>PK</text>{/if}
      {#if column.foreign_key}<text class="key foreign" x="22" {y}>FK</text>{/if}
      <text class="name" x="42" {y}>{truncate(column.name, NAME_MAX)}</text>
      <text class="type" x={placed.width - 8} {y} text-anchor="end">
        {truncate(column.type_name, TYPE_MAX)}
      </text>
    </g>
  {/each}
</g>

<style>
  .box {
    cursor: grab;
  }
  .body {
    fill: var(--bg-raised);
    stroke: var(--border-subtle);
    stroke-width: 1.5;
  }
  .external .body {
    stroke-dasharray: 5 4;
  }
  .header {
    fill: var(--bg-hover);
  }
  text {
    font-family: var(--font-ui);
    font-size: 12px;
    fill: var(--text-primary);
    user-select: none;
  }
  .title {
    font-weight: 600;
  }
  .name {
    font-family: var(--font-code);
  }
  .type {
    fill: var(--text-muted);
    font-size: 11px;
  }
  .key {
    font-size: 9px;
    font-weight: 700;
  }
  .primary {
    fill: var(--cor-atencao);
  }
  .foreign {
    fill: var(--cor-destaque);
  }
</style>
