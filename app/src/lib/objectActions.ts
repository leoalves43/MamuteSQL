import type { ObjectKind } from './types';
import { hasDdl } from './objects';

export type ObjectActionId =
  | 'ddl'
  | 'import'
  | 'edit'
  | 'duplicate'
  | 'rename'
  | 'dependencies'
  | 'privileges'
  | 'maintenance'
  | 'drop';

export interface ObjectAction {
  id: ObjectActionId;
  /** True when the action exists for the kind but is blocked now (e.g. read-only connection). */
  blockedByReadOnly: boolean;
}

const RELATIONS: ObjectKind[] = ['table', 'view', 'materialized_view'];

/** Which actions the object menu offers for `kind`, in display order. */
export function actionsFor(kind: ObjectKind, readOnly: boolean): ObjectAction[] {
  const wanted: [boolean, ObjectActionId, boolean][] = [
    [hasDdl(kind), 'ddl', false],
    [kind === 'table', 'import', readOnly],
    [kind === 'table', 'edit', false],
    [true, 'duplicate', readOnly],
    [true, 'rename', readOnly],
    [RELATIONS.includes(kind), 'dependencies', false],
    [['table', 'view', 'sequence'].includes(kind), 'privileges', false],
    [['table', 'materialized_view'].includes(kind), 'maintenance', readOnly],
    [true, 'drop', readOnly],
  ];
  return wanted
    .filter(([applies]) => applies)
    .map(([, id, blockedByReadOnly]) => ({ id, blockedByReadOnly }));
}
