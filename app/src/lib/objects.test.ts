import { describe, expect, it } from 'vitest';
import { groupObjects, hasDdl, validateDuplicate, isFolderOpen } from './objects';
import type { CatalogObject, DuplicateRequest } from './types';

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

describe('validateDuplicate', () => {
  const base: DuplicateRequest = {
    schema: 'geo',
    name: 'orders',
    target_schema: 'geo',
    new_name: 'orders_copy',
    include_data: false,
    include_foreign_keys: true,
  };

  it('accepts a new name and a different schema with the same name', () => {
    expect(validateDuplicate(base)).toEqual([]);
    expect(validateDuplicate({ ...base, new_name: 'orders', target_schema: 'archive' })).toEqual(
      [],
    );
  });

  it('rejects empty, over-long and self-targeting names, quoting the value', () => {
    expect(validateDuplicate({ ...base, new_name: '  ' })[0]).toContain('empty');
    expect(validateDuplicate({ ...base, new_name: 'é'.repeat(32) })[0]).toContain('63 bytes');
    expect(validateDuplicate({ ...base, new_name: 'orders' })[0]).toContain('geo.orders');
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
