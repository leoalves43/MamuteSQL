import { describe, expect, it } from 'vitest';
import {
  BOX_WIDTH,
  boxHeight,
  layoutBoxes,
  linkPath,
  type BoxSpec,
  type PlacedBox,
} from './erLayout';

const box = (id: string, columns = 3): BoxSpec => ({ id, columns });

const overlap = (a: PlacedBox, b: PlacedBox): boolean =>
  a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;

const distance = (a: PlacedBox, b: PlacedBox): number => Math.hypot(a.x - b.x, a.y - b.y);

describe('layoutBoxes', () => {
  it('places every box once and never on top of another', () => {
    const boxes = Array.from({ length: 40 }, (_, i) => box(`t${i}`, 2 + (i % 7)));
    const edges = boxes.slice(1).map((b, i) => ({ from: b.id, to: `t${Math.floor(i / 3)}` }));
    const placed = layoutBoxes(boxes, edges);
    expect(placed).toHaveLength(40);
    expect(new Set(placed.map((p) => p.id)).size).toBe(40);
    for (let i = 0; i < placed.length; i++)
      for (let j = i + 1; j < placed.length; j++)
        expect(overlap(placed[i] as PlacedBox, placed[j] as PlacedBox)).toBe(false);
  });

  it('puts tables that point at each other closer than tables that do not', () => {
    const boxes = ['a', 'b', 'c', 'd', 'e', 'f'].map((id) => box(id));
    const placed = layoutBoxes(boxes, [
      { from: 'a', to: 'b' },
      { from: 'c', to: 'd' },
    ]);
    const at = (id: string) => placed.find((p) => p.id === id) as PlacedBox;
    expect(distance(at('a'), at('b'))).toBeLessThan(distance(at('a'), at('e')));
    expect(distance(at('c'), at('d'))).toBeLessThan(distance(at('c'), at('f')));
  });

  it('gives the same picture for the same input, whatever the input order', () => {
    const boxes = ['x', 'y', 'z'].map((id) => box(id));
    const edges = [{ from: 'x', to: 'z' }];
    expect(layoutBoxes([...boxes].reverse(), edges)).toEqual(layoutBoxes(boxes, edges));
  });

  it('ignores links to tables that are not drawn and self links for placement', () => {
    const placed = layoutBoxes(
      [box('a'), box('b')],
      [
        { from: 'a', to: 'ghost' },
        { from: 'b', to: 'b' },
      ],
    );
    expect(placed).toHaveLength(2);
  });

  it('sizes a box by its columns and lays out 300 tables quickly', () => {
    expect(boxHeight(0)).toBeLessThan(boxHeight(5));
    const boxes = Array.from({ length: 300 }, (_, i) => box(`t${i}`, 5));
    const edges = boxes.slice(1).map((b, i) => ({ from: b.id, to: `t${i}` }));
    const started = Date.now();
    expect(layoutBoxes(boxes, edges)).toHaveLength(300);
    expect(Date.now() - started).toBeLessThan(1000);
  });

  it('handles no tables', () => {
    expect(layoutBoxes([], [])).toEqual([]);
  });
});

describe('linkPath', () => {
  const left: PlacedBox = { id: 'l', x: 0, y: 0, width: BOX_WIDTH, height: 100 };
  const right: PlacedBox = { id: 'r', x: 400, y: 0, width: BOX_WIDTH, height: 100 };

  it('runs from the edge of one box to the edge of the other', () => {
    expect(linkPath(left, right)).toBe(`M ${BOX_WIDTH} 50 L 400 50`);
  });

  it('draws a loop for a table that points at itself', () => {
    expect(linkPath(left, left)).toContain('C');
  });
});
