import type { TableColumns } from './types';

export type SqlNamespace = { [name: string]: string[] | SqlNamespace };

/**
 * Autocomplete namespace: every table under its schema (`geo.people`) and, for schemas on the
 * search_path, also unqualified (`people`). Earlier path entries win a name clash, like PostgreSQL.
 */
export function buildSqlSchema(tables: TableColumns[], searchPath: string[]): SqlNamespace {
  const namespace: SqlNamespace = {};
  for (const table of tables) {
    const bucket = namespace[table.schema];
    const children = Array.isArray(bucket) ? {} : (bucket ?? {});
    children[table.name] = table.columns;
    namespace[table.schema] = children;
  }
  for (const schema of searchPath) {
    for (const table of tables.filter((candidate) => candidate.schema === schema)) {
      if (!(table.name in namespace)) namespace[table.name] = table.columns;
    }
  }
  return namespace;
}
