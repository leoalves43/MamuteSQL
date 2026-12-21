import { describe, expect, it } from 'vitest';
import { matchingSchemas, searchesAllSchemas } from './schemaSearch';
import type { CatalogObject } from './types';

const table = (schema: string, name: string): CatalogObject => ({ schema, name, kind: 'table' });
const schemas = ['audit', 'entidade001', 'entidade002'];
const loaded = {
  audit: [table('audit', 'log')],
  entidade002: [table('entidade002', 'iptu_carnes')],
};

describe('search across schemas', () => {
  it('starts at two letters', () => {
    expect(searchesAllSchemas(' i ')).toBe(false);
    expect(searchesAllSchemas('ip')).toBe(true);
    expect(matchingSchemas(schemas, loaded, 'i')).toEqual(schemas);
  });

  it('keeps only the schemas with a match', () => {
    expect(matchingSchemas(schemas, loaded, 'IPTU')).toEqual(['entidade002']);
    expect(matchingSchemas(schemas, loaded, 'nada')).toEqual([]);
  });
});
