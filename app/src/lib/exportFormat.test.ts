import { describe, expect, it } from 'vitest';
import { buildFormat, defaultChoice, defaultFileName, validateChoice } from './exportFormat';

describe('buildFormat', () => {
  it('maps each choice to the shape the Rust side deserializes', () => {
    expect(buildFormat(defaultChoice)).toEqual({ kind: 'xlsx' });
    expect(buildFormat({ ...defaultChoice, kind: 'csv', delimiter: ',', bom: false })).toEqual({
      kind: 'csv',
      delimiter: ',',
      bom: false,
    });
    expect(buildFormat({ ...defaultChoice, kind: 'sql', table: ' geo.people ' })).toEqual({
      kind: 'sql',
      table: 'geo.people',
    });
  });
});

describe('validateChoice', () => {
  it('needs a table for SQL and a one-character delimiter for CSV, naming the bad value', () => {
    expect(validateChoice({ ...defaultChoice, kind: 'sql' })[0]).toContain('Table name');
    expect(validateChoice({ ...defaultChoice, kind: 'csv', delimiter: ';;' })[0]).toContain('";;"');
    expect(validateChoice(defaultChoice)).toEqual([]);
  });
});

describe('defaultFileName', () => {
  it('keeps letters (accents included), replaces separators and never returns an empty name', () => {
    expect(defaultFileName('xlsx', 'Geo Produção 2')).toBe('Geo_Produção_2.xlsx');
    expect(defaultFileName('csv', '///')).toBe('query.csv');
  });
});
