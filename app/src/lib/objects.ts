import type { CatalogObject, DuplicateRequest, ObjectKind } from './types';

export interface ObjectGroup {
  kind: ObjectKind;
  label: string;
  objects: CatalogObject[];
}

const GROUP_ORDER: { kind: ObjectKind; label: string }[] = [
  { kind: 'table', label: 'Tables' },
  { kind: 'view', label: 'Views' },
  { kind: 'materialized_view', label: 'Materialized views' },
  { kind: 'function', label: 'Functions' },
  { kind: 'procedure', label: 'Procedures' },
  { kind: 'sequence', label: 'Sequences' },
  { kind: 'foreign_table', label: 'Foreign tables' },
  { kind: 'domain', label: 'Domains' },
  { kind: 'enum_type', label: 'Enum types' },
  { kind: 'composite_type', label: 'Composite types' },
];

/** Groups in a fixed order, drops empty groups, and keeps names matching `filter` (case-insensitive). */
export function groupObjects(objects: CatalogObject[], filter: string): ObjectGroup[] {
  const needle = filter.trim().toLowerCase();
  const kept = objects.filter((object) => object.name.toLowerCase().includes(needle));
  return GROUP_ORDER.map(({ kind, label }) => ({
    kind,
    label,
    objects: kept.filter((object) => object.kind === kind),
  })).filter((group) => group.objects.length > 0);
}

/** Everything but foreign tables has DDL to show. */
export function hasDdl(kind: ObjectKind): boolean {
  return kind !== 'foreign_table';
}

/** Empty list means the request can be sent. */
export function validateDuplicate(request: DuplicateRequest): string[] {
  const newName = request.new_name.trim();
  if (!newName) return ['New table name is empty; expected e.g. "orders_copy".'];
  if (new TextEncoder().encode(newName).length > 63) {
    return [`New table name "${newName}" is longer than 63 bytes, the PostgreSQL limit.`];
  }
  if (request.schema === request.target_schema && request.name === newName) {
    return [`Target ${request.schema}.${newName} is the source itself; change the name or schema.`];
  }
  return [];
}
