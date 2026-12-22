// Spec 016: the state of the ER diagram window: data, filter, drawing position and dragging.
import { diagramGraph, needsConfirmation, type DiagramGraph } from './erFilter';
import { layoutBoxes, type PlacedBox } from './erLayout';
import type { ErDiagram } from './types';

export interface ErBackend {
  load(): Promise<ErDiagram>;
}

export interface Viewport {
  x: number;
  y: number;
  scale: number;
}

const MIN_SCALE = 0.1;
const MAX_SCALE = 3;
const FIT_MARGIN = 24;

export class ErView {
  diagram = $state<ErDiagram | null>(null);
  filter = $state('');
  error = $state('');
  loading = $state(false);
  /** The owner said to draw a big schema whole. */
  confirmed = $state(false);
  viewport = $state<Viewport>({ x: 24, y: 24, scale: 1 });
  /** Boxes the owner dragged, by id; the rest keep the automatic place. */
  moved = $state<Record<string, { x: number; y: number }>>({});

  constructor(private readonly backend: ErBackend) {}

  async load(): Promise<void> {
    this.loading = true;
    this.error = '';
    try {
      this.diagram = await this.backend.load();
    } catch (failure) {
      this.error = String(failure);
    } finally {
      this.loading = false;
    }
  }

  get tableCount(): number {
    return this.diagram?.tables.length ?? 0;
  }

  /** A big schema with no filter waits for the owner's word before it is drawn. */
  get tooBig(): boolean {
    const unfiltered = this.filter.trim() === '';
    return unfiltered && !this.confirmed && needsConfirmation(this.tableCount);
  }

  graph = $derived.by<DiagramGraph>(() => {
    if (!this.diagram || this.tooBig) return { boxes: [], links: [], edges: [] };
    return diagramGraph(this.diagram, this.filter);
  });

  private automatic = $derived.by<PlacedBox[]>(() =>
    layoutBoxes(
      this.graph.boxes.map((box) => ({ id: box.id, columns: box.columns.length })),
      this.graph.edges,
    ),
  );

  get placed(): PlacedBox[] {
    return this.automatic.map((box) => ({ ...box, ...this.moved[box.id] }));
  }

  moveBox(id: string, dx: number, dy: number): void {
    const box = this.placed.find((candidate) => candidate.id === id);
    if (!box) return;
    this.moved[id] = { x: box.x + dx / this.viewport.scale, y: box.y + dy / this.viewport.scale };
  }

  pan(dx: number, dy: number): void {
    this.viewport = { ...this.viewport, x: this.viewport.x + dx, y: this.viewport.y + dy };
  }

  /** Zooms keeping the drawing point under `anchor` (window pixels) where it is. */
  zoom(factor: number, anchor: { x: number; y: number }): void {
    const { x, y, scale } = this.viewport;
    const next = Math.min(MAX_SCALE, Math.max(MIN_SCALE, scale * factor));
    const ratio = next / scale;
    this.viewport = {
      x: anchor.x - (anchor.x - x) * ratio,
      y: anchor.y - (anchor.y - y) * ratio,
      scale: next,
    };
  }

  /** Scales and moves the drawing so every box shows inside a window of `size`. */
  fit(size: { width: number; height: number }): void {
    const boxes = this.placed;
    if (boxes.length === 0) return;
    const right = Math.max(...boxes.map((box) => box.x + box.width));
    const bottom = Math.max(...boxes.map((box) => box.y + box.height));
    const left = Math.min(...boxes.map((box) => box.x));
    const top = Math.min(...boxes.map((box) => box.y));
    const scale = Math.min(
      1,
      (size.width - 2 * FIT_MARGIN) / (right - left),
      (size.height - 2 * FIT_MARGIN) / (bottom - top),
    );
    const clamped = Math.max(MIN_SCALE, scale);
    this.viewport = {
      x: FIT_MARGIN - left * clamped,
      y: FIT_MARGIN - top * clamped,
      scale: clamped,
    };
  }
}
