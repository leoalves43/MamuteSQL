import type { ColumnDef, ConstraintDef, IndexDef, TableDef, TableEdit } from './types';
import { t } from './i18n/index.svelte';

export function blankColumn(): ColumnDef {
  return {
    name: '',
    type_name: 'text',
    not_null: false,
    default: null,
    identity: null,
    generated: null,
  };
}

export function blankConstraint(): ConstraintDef {
  return { name: '', definition: '', is_foreign_key: false };
}

export function blankIndex(): IndexDef {
  return { name: '', definition: '' };
}

/** Starting point of the editor: every column linked to itself so renames are detected. */
export function editFromDefinition(table: TableDef): TableEdit {
  return {
    name: table.name,
    columns: table.columns.map((column) => ({ original: column.name, column: { ...column } })),
    constraints: table.constraints.map((constraint) => ({ ...constraint })),
    indexes: table.indexes.map((index) => ({ ...index })),
  };
}

function duplicates(names: string[]): string[] {
  return names.filter((name, position) => name && names.indexOf(name) !== position);
}

/** Problems that would make the generated script wrong; empty means the edit may be sent. */
export function validateTableEdit(edit: TableEdit): string[] {
  const problems: string[] = [];
  if (!edit.name.trim()) problems.push(t('te.nameEmpty'));
  if (edit.columns.length === 0) problems.push(t('te.noColumns'));
  for (const { column } of edit.columns) {
    if (!column.name.trim()) problems.push(t('te.columnNoName'));
    if (!column.type_name.trim()) problems.push(t('te.columnNoType', { name: column.name }));
  }
  const repeated = duplicates(edit.columns.map((c) => c.column.name));
  if (repeated.length) problems.push(t('te.columnRepeated', { name: repeated[0] ?? '' }));
  for (const constraint of edit.constraints) {
    if (!constraint.name.trim() || !constraint.definition.trim()) {
      problems.push(t('te.constraintIncomplete'));
    }
  }
  for (const index of edit.indexes) {
    if (!index.name.trim() || !index.definition.trim()) {
      problems.push(t('te.indexIncomplete'));
    }
  }
  return problems;
}
