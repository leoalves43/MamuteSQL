// Spec 016: where each table box goes and how a foreign key line reaches it. Pure, no DOM.

export const BOX_WIDTH = 220;
export const HEADER_HEIGHT = 28;
export const ROW_HEIGHT = 20;
const GAP_X = 70;
const GAP_Y = 50;

export interface BoxSpec {
  id: string;
  columns: number;
}
export interface Edge {
  from: string;
  to: string;
}
export interface PlacedBox {
  id: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

export const boxHeight = (columns: number): number => HEADER_HEIGHT + columns * ROW_HEIGHT + 8;

/** Boxes that touch each other through `edges`, found from the first id of each group. */
function components(ids: string[], edges: Edge[]): string[][] {
  const next = new Map<string, string[]>(ids.map((id) => [id, []]));
  for (const { from, to } of edges) {
    if (from === to || !next.has(from) || !next.has(to)) continue;
    next.get(from)?.push(to);
    next.get(to)?.push(from);
  }
  const seen = new Set<string>();
  const groups: string[][] = [];
  for (const start of ids) {
    if (seen.has(start)) continue;
    groups.push(breadthFirst(start, next, seen));
  }
  return groups;
}

/** Visit order from `start`, busiest neighbours first, so linked tables end up side by side. */
function breadthFirst(start: string, next: Map<string, string[]>, seen: Set<string>): string[] {
  const order: string[] = [];
  const queue = [start];
  seen.add(start);
  while (queue.length > 0) {
    const id = queue.shift() as string;
    order.push(id);
    const around = (next.get(id) ?? []).filter((other) => !seen.has(other));
    around.sort(
      (a, b) => (next.get(b)?.length ?? 0) - (next.get(a)?.length ?? 0) || a.localeCompare(b),
    );
    for (const other of around) {
      seen.add(other);
      queue.push(other);
    }
  }
  return order;
}

/** Fills rows left to right; a row ends after `perRow` boxes. Returns the block's size. */
function placeGrid(
  order: string[],
  heights: Map<string, number>,
  perRow: number,
  origin: { x: number; y: number },
  into: PlacedBox[],
): { width: number; height: number } {
  let y = origin.y;
  let width = 0;
  for (let first = 0; first < order.length; first += perRow) {
    const row = order.slice(first, first + perRow);
    const rowHeight = Math.max(...row.map((id) => heights.get(id) ?? 0));
    row.forEach((id, column) => {
      const x = origin.x + column * (BOX_WIDTH + GAP_X);
      into.push({ id, x, y, width: BOX_WIDTH, height: heights.get(id) ?? 0 });
    });
    width = Math.max(width, row.length * (BOX_WIDTH + GAP_X) - GAP_X);
    y += rowHeight + GAP_Y;
  }
  return { width, height: y - GAP_Y - origin.y };
}

/**
 * Connected tables sit next to each other; each group is a block, blocks are packed in rows,
 * and tables with no foreign key go last. The same input always gives the same picture.
 */
export function layoutBoxes(boxes: BoxSpec[], edges: Edge[]): PlacedBox[] {
  const sorted = [...boxes].sort((a, b) => a.id.localeCompare(b.id));
  const heights = new Map(sorted.map((box) => [box.id, boxHeight(box.columns)]));
  const groups = components(
    sorted.map((box) => box.id),
    edges,
  );
  const linked = groups.filter((group) => group.length > 1);
  const alone = groups.filter((group) => group.length === 1).flat();
  const blocks = alone.length > 0 ? [...linked, alone] : linked;
  const wide = Math.ceil(Math.sqrt(sorted.length));
  const placed: PlacedBox[] = [];
  packBlocks(blocks, heights, wide, placed);
  return placed;
}

function packBlocks(
  blocks: string[][],
  heights: Map<string, number>,
  wide: number,
  placed: PlacedBox[],
): void {
  const maxRowWidth = (BOX_WIDTH + GAP_X) * Math.max(wide, 2);
  let cursor = { x: 0, y: 0 };
  let rowBottom = 0;
  for (const block of blocks) {
    const perRow = Math.max(1, Math.min(Math.ceil(Math.sqrt(block.length)), wide));
    const size = placeBlockAt(block, heights, perRow, cursor, maxRowWidth, rowBottom, placed);
    cursor = size.next;
    rowBottom = size.bottom;
  }
}

function placeBlockAt(
  block: string[],
  heights: Map<string, number>,
  perRow: number,
  cursor: { x: number; y: number },
  maxRowWidth: number,
  rowBottom: number,
  placed: PlacedBox[],
): { next: { x: number; y: number }; bottom: number } {
  const blockWidth = Math.min(perRow, block.length) * (BOX_WIDTH + GAP_X) - GAP_X;
  const wraps = cursor.x > 0 && cursor.x + blockWidth > maxRowWidth;
  const origin = wraps ? { x: 0, y: rowBottom + GAP_Y } : cursor;
  const size = placeGrid(block, heights, perRow, origin, placed);
  return {
    next: { x: origin.x + size.width + GAP_X * 2, y: origin.y },
    bottom: Math.max(wraps ? 0 : rowBottom, origin.y + size.height),
  };
}

/** The SVG path of a foreign key line, from the edge of one box to the edge of the other. */
export function linkPath(from: PlacedBox, to: PlacedBox): string {
  if (from.id === to.id) return selfLoop(from);
  const a = center(from);
  const b = center(to);
  const start = clip(from, a, b);
  const end = clip(to, b, a);
  return `M ${start.x} ${start.y} L ${end.x} ${end.y}`;
}

const center = (box: PlacedBox) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });

/** Where the segment from `inside` toward `outside` leaves `box`. */
function clip(box: PlacedBox, inside: { x: number; y: number }, outside: { x: number; y: number }) {
  const dx = outside.x - inside.x;
  const dy = outside.y - inside.y;
  const scaleX = dx === 0 ? Infinity : box.width / 2 / Math.abs(dx);
  const scaleY = dy === 0 ? Infinity : box.height / 2 / Math.abs(dy);
  const scale = Math.min(scaleX, scaleY);
  return { x: Math.round(inside.x + dx * scale), y: Math.round(inside.y + dy * scale) };
}

function selfLoop(box: PlacedBox): string {
  const x = box.x + box.width;
  const top = box.y + HEADER_HEIGHT;
  return `M ${x} ${top} C ${x + 50} ${top - 10}, ${x + 50} ${top + 40}, ${x} ${top + 30}`;
}

export const NAME_MAX = 14;
export const TYPE_MAX = 10;

/** `text` cut to `max` characters, with an ellipsis when it was longer. */
export const truncate = (text: string, max: number): string =>
  text.length > max ? `${text.slice(0, max - 1)}…` : text;
