import { describe, expect, it } from 'vitest';
import { filterRows, nextSort, sortRows, type Row } from './gridView';

const rows: Row[] = [
  ['10', 'b'],
  ['9', 'A'],
  [null, 'c'],
  ['100', null],
];

describe('nextSort', () => {
  it('cycles asc, desc, none on one column', () => {
    const asc = nextSort(null, 1);
    expect(asc).toEqual({ column: 1, direction: 'asc' });
    const desc = nextSort(asc, 1);
    expect(desc).toEqual({ column: 1, direction: 'desc' });
    expect(nextSort(desc, 1)).toBeNull();
  });
  it('restarts at asc when another column is clicked', () => {
    expect(nextSort({ column: 0, direction: 'desc' }, 2)).toEqual({ column: 2, direction: 'asc' });
  });
});

describe('sortRows', () => {
  it('orders numeric strings numerically, NULL last', () => {
    const sorted = sortRows(rows, { column: 0, direction: 'asc' });
    expect(sorted.map((r) => r[0])).toEqual(['9', '10', '100', null]);
  });
  it('keeps NULL last when descending', () => {
    const sorted = sortRows(rows, { column: 0, direction: 'desc' });
    expect(sorted.map((r) => r[0])).toEqual(['100', '10', '9', null]);
  });
  it('does not mutate the input and returns it untouched without a sort', () => {
    expect(sortRows(rows, null)).toBe(rows);
    sortRows(rows, { column: 0, direction: 'asc' });
    expect(rows[0]?.[0]).toBe('10');
  });
});

describe('filterRows', () => {
  it('matches any cell case-insensitively', () => {
    expect(filterRows(rows, 'a')).toEqual([['9', 'A']]);
  });
  it('keeps everything for blank text and never matches NULL', () => {
    expect(filterRows(rows, '  ')).toBe(rows);
    expect(filterRows(rows, 'null')).toEqual([]);
  });
});
