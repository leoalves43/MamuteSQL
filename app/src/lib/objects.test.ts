import { describe, expect, it } from 'vitest';
import { groupObjects, hasDdl, validateNewName, isFolderOpen } from './objects';
import type { CatalogObject } from './types';

const objects: CatalogObject[] = [
  { schema: 's', name: 'orders', kind: 'table' },
  { schema: 's', name: 'v_orders', kind: 'view' },
  { schema: 's', name: 'people', kind: 'table' },
  { schema: 's', name: 'f', kind: 'function' },
];

describe('groupObjects', () => {
  it('orders groups, hides empty ones and keeps the incoming order inside a group', () => {
    const groups = groupObjects(objects, '');
    expect(groups.map((group) => group.label)).toEqual(['Tables', 'Views', 'Functions']);
    expect(groups[0]?.objects.map((object) => object.name)).toEqual(['orders', 'people']);
  });

  it('filters by name ignoring case and drops groups left empty', () => {
    const groups = groupObjects(objects, ' ORD ');
    expect(groups.map((group) => group.label)).toEqual(['Tables', 'Views']);
    expect(groups[0]?.objects).toHaveLength(1);
  });
});

describe('hasDdl', () => {
  it('is false only for kinds the driver cannot script yet', () => {
    expect(hasDdl('table') && hasDdl('procedure') && hasDdl('materialized_view')).toBe(true);
    expect(hasDdl('sequence') && hasDdl('domain') && hasDdl('enum_type')).toBe(true);
    expect(hasDdl('foreign_table')).toBe(false);
  });
});

describe('validateNewName', () => {
  const source: CatalogObject = { schema: 'geo', name: 'orders', kind: 'table' };

  it('accepts a new name, or the same name in another schema', () => {
    expect(validateNewName(source, 'geo', 'orders_copy')).toBe('');
    expect(validateNewName(source, 'archive', 'orders')).toBe('');
  });

  it('rejects empty, over-long and unchanged names, quoting the value', () => {
    expect(validateNewName(source, 'geo', '  ')).toContain('empty');
    expect(validateNewName(source, 'geo', 'é'.repeat(32))).toContain('63 bytes');
    expect(validateNewName(source, 'geo', 'orders')).toContain('geo.orders');
  });
});

describe('isFolderOpen', () => {
  it('starts closed, remembers what was opened per schema, and opens everything on a search', () => {
    const opened = { 'geo/table': true };
    expect(isFolderOpen(opened, 'geo', 'table', '')).toBe(true);
    expect(isFolderOpen(opened, 'geo', 'view', '')).toBe(false);
    expect(isFolderOpen(opened, 'public', 'table', '')).toBe(false);
    expect(isFolderOpen({}, 'geo', 'view', 'ped')).toBe(true);
  });
});
