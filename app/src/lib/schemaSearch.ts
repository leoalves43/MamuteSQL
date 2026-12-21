// The sidebar search reaches schemas that were never opened (owner request, after 2.0.0).
import { groupObjects } from './objects';
import type { CatalogObject } from './types';

/** One letter would open nearly every object of a large database. */
const MIN_CHARS = 2;

export function searchesAllSchemas(filter: string): boolean {
  return filter.trim().length >= MIN_CHARS;
}

/**
 * The schemas the tree lists: all of them, or while searching only those with a match.
 *
 * `matchingSchemas(['a', 'b'], {}, '') // ['a', 'b']`
 */
export function matchingSchemas(
  schemas: string[],
  loaded: Record<string, CatalogObject[]>,
  filter: string,
): string[] {
  if (!searchesAllSchemas(filter)) return schemas;
  return schemas.filter((schema) => groupObjects(loaded[schema] ?? [], filter).length > 0);
}
