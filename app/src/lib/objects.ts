import type { CatalogObject, DuplicateRequest, ObjectKind } from './types';
import { t } from './i18n/index.svelte';

export interface ObjectGroup {
  kind: ObjectKind;
  label: string;
  objects: CatalogObject[];
}

const GROUP_ORDER: ObjectKind[] = [
  'table',
  'view',
  'materialized_view',
  'function',
  'procedure',
  'sequence',
  'foreign_table',
  'domain',
  'enum_type',
  'composite_type',
];

/** Groups in a fixed order, drops empty groups, and keeps names matching `filter` (case-insensitive). */
export function groupObjects(objects: CatalogObject[], filter: string): ObjectGroup[] {
  const needle = filter.trim().toLowerCase();
  const kept = objects.filter((object) => object.name.toLowerCase().includes(needle));
  return GROUP_ORDER.map((kind) => ({
    kind,
    label: t(`group.${kind}`),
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
  if (!newName) return [t('dup.nameEmpty')];
  if (new TextEncoder().encode(newName).length > 63) {
    return [t('dup.nameTooLong', { name: newName })];
  }
  if (request.schema === request.target_schema && request.name === newName) {
    return [t('dup.sameAsSource', { schema: request.schema, name: newName })];
  }
  return [];
}

/**
 * Whether a category folder of a schema shows its objects. A search opens every folder, so that
 * matches are never hidden.
 *
 * `isFolderOpen({ 'geo/table': true }, 'geo', 'table', '') // true`
 */
export function isFolderOpen(
  opened: Record<string, boolean>,
  schema: string,
  kind: ObjectKind,
  filter: string,
): boolean {
  return filter.trim() !== '' || !!opened[`${schema}/${kind}`];
}
