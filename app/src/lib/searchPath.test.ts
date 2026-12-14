import { describe, expect, it } from 'vitest';
import { buildSqlSchema } from './sqlSchema';
import { loadableSchemas, pathLabel, promoteSchema, removeSchema } from './searchPath';
import type { TableColumns } from './types';

describe('search path edits', () => {
  it('promotes a schema to the front, adding it when absent', () => {
    expect(promoteSchema(['public', 'geo'], 'geo')).toEqual(['geo', 'public']);
    expect(promoteSchema(['public'], 'geo')).toEqual(['geo', 'public']);
    expect(promoteSchema(['geo'], 'geo')).toEqual(['geo']);
  });

  it('removes a schema and labels an empty path as default', () => {
    expect(removeSchema(['a', 'b'], 'a')).toEqual(['b']);
    expect(pathLabel([])).toBe('default');
    expect(pathLabel(['a', 'b'])).toBe('a, b');
  });

  it('only loads path schemas that exist ($user may not)', () => {
    expect(loadableSchemas(['$user', 'public'], ['public', 'geo'])).toEqual(['public']);
  });
});

describe('buildSqlSchema', () => {
  const tables: TableColumns[] = [
    { schema: 'geo', name: 'people', columns: ['id', 'name'] },
    { schema: 'public', name: 'people', columns: ['pid'] },
    { schema: 'public', name: 'orders', columns: ['n'] },
  ];

  it('qualifies every table and unqualifies those on the path, first path entry winning', () => {
    const namespace = buildSqlSchema(tables, ['geo', 'public']);
    expect(namespace['geo']).toEqual({ people: ['id', 'name'] });
    expect(namespace['public']).toEqual({ people: ['pid'], orders: ['n'] });
    expect(namespace['people']).toEqual(['id', 'name']);
    expect(namespace['orders']).toEqual(['n']);
  });

  it('switching the path order changes which unqualified table wins', () => {
    expect(buildSqlSchema(tables, ['public', 'geo'])['people']).toEqual(['pid']);
  });

  it('does not unqualify tables of schemas outside the path', () => {
    expect(buildSqlSchema(tables, [])['orders']).toBeUndefined();
  });
});
