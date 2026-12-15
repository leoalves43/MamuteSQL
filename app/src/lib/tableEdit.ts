import type { ColumnDef, ConstraintDef, IndexDef, TableDef, TableEdit } from './types';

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
  if (!edit.name.trim()) problems.push('Table name is empty; expected a name.');
  if (edit.columns.length === 0) problems.push('A table needs at least one column.');
  for (const { column } of edit.columns) {
    if (!column.name.trim()) problems.push('A column has no name; expected a name.');
    if (!column.type_name.trim())
      problems.push(`Column "${column.name}" has no type; expected e.g. integer.`);
  }
  const repeated = duplicates(edit.columns.map((c) => c.column.name));
  if (repeated.length)
    problems.push(`Column name "${repeated[0]}" is used twice; expected unique names.`);
  for (const constraint of edit.constraints) {
    if (!constraint.name.trim() || !constraint.definition.trim()) {
      problems.push('Every constraint needs a name and a definition, like PRIMARY KEY (id).');
    }
  }
  for (const index of edit.indexes) {
    if (!index.name.trim() || !index.definition.trim()) {
      problems.push('Every index needs a name and a full CREATE INDEX statement.');
    }
  }
  return problems;
}
