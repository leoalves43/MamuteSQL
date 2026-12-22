import { describe, expect, it } from 'vitest';
import { BIG_SCHEMA, diagramGraph, needsConfirmation, visibleNames } from './erFilter';
import type { ErDiagram, ErLink } from './types';

const link = (from: string, to: string, schema = 'main'): ErLink => ({
  name: `${from}_${to}_fk`,
  from_table: from,
  from_columns: ['id'],
  to_schema: schema,
  to_table: to,
  to_columns: ['id'],
});

const table = (name: string) => ({ name, columns: [] });

const diagram: ErDiagram = {
  schema: 'main',
  tables: ['orders', 'person', 'items', 'audit'].map(table),
  links: [link('orders', 'person'), link('items', 'orders'), link('audit', 'country', 'other')],
};

describe('visibleNames', () => {
  it('shows everything without a filter', () => {
    expect(visibleNames(diagram, '  ').size).toBe(4);
  });

  it('adds the tables on either side of a match, and no more', () => {
    expect([...visibleNames(diagram, 'ORD')].sort()).toEqual(['items', 'orders', 'person']);
    expect([...visibleNames(diagram, 'person')].sort()).toEqual(['orders', 'person']);
  });
});

describe('diagramGraph', () => {
  it('draws a table of another schema as a marked box', () => {
    const graph = diagramGraph(diagram, '');
    const other = graph.boxes.find((box) => box.id === 'other.country');
    expect(other?.external).toBe(true);
    expect(graph.edges).toContainEqual({ from: 'audit', to: 'other.country' });
  });

  it('keeps only the lines of drawn tables', () => {
    const graph = diagramGraph(diagram, 'person');
    expect(graph.boxes.map((box) => box.id).sort()).toEqual(['orders', 'person']);
    expect(graph.edges).toEqual([{ from: 'orders', to: 'person' }]);
  });
});

describe('lines of the filtered diagram', () => {
  it('leaves out a table that matched only by being a neighbour of a neighbour', () => {
    const graph = diagramGraph(diagram, 'items');
    expect(graph.boxes.map((box) => box.id).sort()).toEqual(['items', 'orders']);
    expect(graph.edges).toEqual([{ from: 'items', to: 'orders' }]);
  });
});

describe('needsConfirmation', () => {
  it('asks only above the limit', () => {
    expect(needsConfirmation(BIG_SCHEMA)).toBe(false);
    expect(needsConfirmation(BIG_SCHEMA + 1)).toBe(true);
  });
});
