// Spec 016: which tables of a schema are drawn, and the boxes and lines they make.
import type { Edge } from './erLayout';
import type { ErColumn, ErDiagram, ErLink } from './types';

/** Above this many tables the window asks before drawing them all. */
export const BIG_SCHEMA = 200;

export interface DiagramBox {
  /** `table`, or `schema.table` for a table of another schema. */
  id: string;
  title: string;
  schema: string;
  table: string;
  columns: ErColumn[];
  /** Belongs to another schema: only its name is known. */
  external: boolean;
}

export interface DiagramGraph {
  boxes: DiagramBox[];
  links: ErLink[];
  edges: Edge[];
}

export const needsConfirmation = (tableCount: number): boolean => tableCount > BIG_SCHEMA;

/** Tables whose name has `filter`, plus those they point at and those that point at them. */
export function visibleNames(diagram: ErDiagram, filter: string): Set<string> {
  const all = diagram.tables.map((table) => table.name);
  const wanted = filter.trim().toLowerCase();
  if (wanted === '') return new Set(all);
  const hits = new Set(all.filter((name) => name.toLowerCase().includes(wanted)));
  const shown = new Set(hits);
  for (const link of diagram.links) {
    if (link.to_schema !== diagram.schema) continue;
    if (hits.has(link.from_table)) shown.add(link.to_table);
    if (hits.has(link.to_table)) shown.add(link.from_table);
  }
  return shown;
}

export function diagramGraph(diagram: ErDiagram, filter: string): DiagramGraph {
  const shown = visibleNames(diagram, filter);
  const boxes: DiagramBox[] = diagram.tables
    .filter((table) => shown.has(table.name))
    .map((table) => ({
      id: table.name,
      title: table.name,
      schema: diagram.schema,
      table: table.name,
      columns: table.columns,
      external: false,
    }));
  // A line is drawn when both ends are drawn; a table of another schema is always an end.
  const links = diagram.links.filter(
    (link) =>
      shown.has(link.from_table) && (link.to_schema !== diagram.schema || shown.has(link.to_table)),
  );
  const known = new Set(boxes.map((box) => box.id));
  for (const link of links) {
    const id = targetId(link, diagram.schema);
    if (known.has(id)) continue;
    known.add(id);
    boxes.push({
      id,
      title: id,
      schema: link.to_schema,
      table: link.to_table,
      columns: [],
      external: true,
    });
  }
  const edges = links.map((link) => ({
    from: link.from_table,
    to: targetId(link, diagram.schema),
  }));
  return { boxes, links: links.filter((link) => known.has(targetId(link, diagram.schema))), edges };
}

export const targetId = (link: ErLink, schema: string): string =>
  link.to_schema === schema ? link.to_table : `${link.to_schema}.${link.to_table}`;
