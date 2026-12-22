import { describe, expect, it } from 'vitest';
import { diagramBounds, diagramSvg, type ExportColors } from './erExport';
import type { DiagramBox } from './erFilter';
import type { PlacedBox } from './erLayout';

const colors: ExportColors = {
  background: '#000001',
  box: '#000002',
  outline: '#000003',
  header: '#000004',
  text: '#000005',
  muted: '#000006',
  primary: '#000007',
  foreign: '#000008',
  line: '#000009',
};

const placed = (id: string, x: number): PlacedBox => ({ id, x, y: 10, width: 220, height: 80 });

const info = (id: string, external = false): DiagramBox => ({
  id,
  title: id,
  schema: 's',
  table: id,
  external,
  columns: [{ name: 'id', type_name: 'integer', primary_key: true, foreign_key: false }],
});

describe('diagramSvg', () => {
  const boxes = [placed('a<b', 0), placed('c', 400)];
  const infos = new Map([info('a<b'), info('c', true)].map((box) => [box.id, box]));
  const svg = diagramSvg(boxes, infos, [{ from: 'c', to: 'a<b' }], colors);

  it('is a standalone document with the theme colors written out', () => {
    expect(svg.startsWith('<svg xmlns="http://www.w3.org/2000/svg"')).toBe(true);
    expect(svg).toContain('fill="#000001"');
    expect(svg).not.toContain('var(');
  });

  it('draws every table once and escapes their names', () => {
    expect(svg).toContain('a&lt;b');
    expect(svg.match(/translate\(/g)).toHaveLength(2);
    expect(svg).toContain('stroke-dasharray');
    expect(svg).toContain('PK');
  });

  it('draws the foreign key line with its arrow', () => {
    expect(svg).toContain('marker-end="url(#arrow)"');
  });

  it('skips a line whose end is not drawn', () => {
    const lone = diagramSvg(boxes, infos, [{ from: 'c', to: 'ghost' }], colors);
    expect(lone).not.toContain('marker-end');
  });
});

describe('diagramBounds', () => {
  it('wraps every box with a margin, and has a size when there is nothing', () => {
    expect(diagramBounds([placed('a', 0), placed('b', 400)])).toEqual({
      x: -24,
      y: -14,
      width: 668,
      height: 128,
    });
    expect(diagramBounds([]).width).toBeGreaterThan(0);
  });
});
