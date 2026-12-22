import { describe, expect, it } from 'vitest';
import { ErView, type ErBackend } from './er.svelte';
import { BIG_SCHEMA } from './erFilter';
import type { ErDiagram } from './types';

const tables = (count: number) =>
  Array.from({ length: count }, (_, i) => ({
    name: `t${String(i).padStart(3, '0')}`,
    columns: [{ name: 'id', type_name: 'integer', primary_key: true, foreign_key: false }],
  }));

class FakeEr implements ErBackend {
  failure: string | null = null;
  constructor(private readonly diagram: ErDiagram) {}
  load = async () => {
    if (this.failure) throw this.failure;
    return this.diagram;
  };
}

const view = (count: number) =>
  new ErView(new FakeEr({ schema: 's', tables: tables(count), links: [] }));

describe('er view', () => {
  it('loads and draws a small schema at once', async () => {
    const er = view(3);
    await er.load();
    expect(er.tooBig).toBe(false);
    expect(er.placed).toHaveLength(3);
  });

  it('waits for the word before drawing a big schema, unless a filter narrows it', async () => {
    const er = view(BIG_SCHEMA + 1);
    await er.load();
    expect(er.tooBig).toBe(true);
    expect(er.placed).toHaveLength(0);
    er.filter = 't000';
    expect(er.tooBig).toBe(false);
    expect(er.placed).toHaveLength(1);
    er.filter = '';
    er.confirmed = true;
    expect(er.placed).toHaveLength(BIG_SCHEMA + 1);
  });

  it('keeps a dragged box where it was dropped, at any zoom', async () => {
    const er = view(2);
    await er.load();
    const before = er.placed[0]!;
    er.viewport = { x: 0, y: 0, scale: 0.5 };
    er.moveBox(before.id, 50, 20);
    const after = er.placed.find((box) => box.id === before.id)!;
    expect([after.x, after.y]).toEqual([before.x + 100, before.y + 40]);
  });

  it('zooms around a point and stays inside the limits', () => {
    const er = view(0);
    er.zoom(2, { x: 100, y: 100 });
    expect(er.viewport.scale).toBe(2);
    expect(er.viewport.x).toBe(100 - (100 - 24) * 2);
    er.zoom(100, { x: 0, y: 0 });
    expect(er.viewport.scale).toBe(3);
    er.zoom(0.0001, { x: 0, y: 0 });
    expect(er.viewport.scale).toBeCloseTo(0.1);
  });

  it('fits every box into the window', async () => {
    const er = view(30);
    await er.load();
    er.fit({ width: 800, height: 500 });
    for (const box of er.placed) {
      const { x, y, scale } = er.viewport;
      expect(box.x * scale + x).toBeGreaterThanOrEqual(0);
      expect((box.x + box.width) * scale + x).toBeLessThanOrEqual(800);
      expect((box.y + box.height) * scale + y).toBeLessThanOrEqual(500);
    }
  });

  it('shows the failure', async () => {
    const backend = new FakeEr({ schema: 's', tables: [], links: [] });
    backend.failure = 'permission denied for schema s';
    const er = new ErView(backend);
    await er.load();
    expect(er.error).toContain('permission denied');
  });
});
