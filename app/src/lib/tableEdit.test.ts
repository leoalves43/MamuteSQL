import { describe, expect, it } from 'vitest';
import { blankColumn, blankConstraint, editFromDefinition, validateTableEdit } from './tableEdit';
import type { TableDef } from './types';

const table: TableDef = {
  schema: 'app',
  name: 'people',
  columns: [{ ...blankColumn(), name: 'id', type_name: 'integer' }],
  constraints: [{ name: 'people_pkey', definition: 'PRIMARY KEY (id)', is_foreign_key: false }],
  indexes: [],
};

describe('editFromDefinition', () => {
  it('links each column to its own name and copies rather than aliases', () => {
    const edit = editFromDefinition(table);
    expect(edit.columns[0]?.original).toBe('id');
    edit.columns[0]!.column.name = 'changed';
    expect(table.columns[0]?.name).toBe('id');
  });
});

describe('validateTableEdit', () => {
  it('accepts an untouched table', () => {
    expect(validateTableEdit(editFromDefinition(table))).toEqual([]);
  });
  it('flags blank and repeated names with the value', () => {
    const edit = editFromDefinition(table);
    edit.columns.push({ original: null, column: { ...blankColumn(), name: 'id' } });
    edit.columns.push({ original: null, column: blankColumn() });
    const text = validateTableEdit(edit).join(' ');
    expect(text).toContain('"id" is used twice');
    expect(text).toContain('has no name');
  });
  it('flags half-filled constraints and an empty table', () => {
    const edit = editFromDefinition(table);
    edit.constraints.push(blankConstraint());
    edit.columns = [];
    const text = validateTableEdit(edit).join(' ');
    expect(text).toContain('at least one column');
    expect(text).toContain('constraint needs a name');
  });
});
