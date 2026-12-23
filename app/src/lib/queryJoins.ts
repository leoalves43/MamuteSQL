// Spec 022: the join the foreign keys suggest, across the schemas already read.
import type { JoinPair, QuerySource } from './queryDesign';
import type { ErDiagram, ErLink } from './types';

export type Catalogs = Record<string, ErDiagram>;

interface SchemaLink extends ErLink {
  from_schema: string;
}

const linksOf = (catalogs: Catalogs): SchemaLink[] =>
  Object.values(catalogs).flatMap((catalog) =>
    catalog.links.map((link) => ({ ...link, from_schema: catalog.schema })),
  );

const is = (source: QuerySource, schema: string, name: string) =>
  !source.sub && source.schema === schema && source.name === name;

function pairs(other: QuerySource, theirs: string[], mine: string[]): JoinPair[] {
  return mine.map((column, at) => ({ other: { table: other.alias, column: theirs[at]! }, column }));
}

/**
 * The pairs joining `source` to any of `present`; empty when no key links them. A table that
 * references itself joins the new copy as the referenced row (the employee's manager).
 */
export function suggestJoin(
  catalogs: Catalogs,
  present: QuerySource[],
  source: QuerySource,
): JoinPair[] {
  for (const link of linksOf(catalogs)) {
    const child = present.find((other) => is(other, link.from_schema, link.from_table));
    if (child && is(source, link.to_schema, link.to_table)) {
      return pairs(child, link.from_columns, link.to_columns);
    }
    const parent = present.find((other) => is(other, link.to_schema, link.to_table));
    if (parent && is(source, link.from_schema, link.from_table)) {
      return pairs(parent, link.to_columns, link.from_columns);
    }
  }
  return [];
}
