import { describe, expect, it } from 'vitest';
import {
  columnFilterOf,
  distinctValues,
  emptyFilter,
  isEmptyFilter,
  withColumnFilter,
} from './resultFilter';
import type { ColumnFilter } from './types';

const ticked: ColumnFilter = { column: 'id', kind: 'values', values: ['1'], include_null: false };

describe('result filter', () => {
  it('replaces and removes the funnel of one column', () => {
    const filtered = withColumnFilter(emptyFilter(), 'id', ticked);
    expect(columnFilterOf(filtered, 'id')).toEqual(ticked);
    expect(withColumnFilter(filtered, 'id', ticked).columns).toHaveLength(1);
    expect(isEmptyFilter(withColumnFilter(filtered, 'id', null))).toBe(true);
    expect(isEmptyFilter({ condition: '  ', columns: [] })).toBe(true);
  });

  it('lists distinct values in numeric order, keeping NULL and empty apart', () => {
    const rows = [['10'], ['9'], [null], [''], ['9']];
    expect(distinctValues(rows, 0)).toEqual({ values: ['', '9', '10'], hasNull: true, cut: false });
    expect(distinctValues(rows, 0, 2).cut).toBe(true);
  });
});
