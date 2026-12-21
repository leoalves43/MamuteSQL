import { describe, expect, it } from 'vitest';
import { describeCount, describeRun, formatElapsed } from './runStatus';

const update = { columns: [], rows: [], rows_affected: 3, truncated: false };

describe('run status', () => {
  it('formats elapsed time in seconds and minutes', () => {
    expect(formatElapsed(400)).toBe('0 s');
    expect(formatElapsed(59_999)).toBe('59 s');
    expect(formatElapsed(65_000)).toBe('1 min 05 s');
  });
  it('reports affected rows for statements without a result', () => {
    expect(describeCount(update)).toContain('3');
    expect(describeCount(update)).toContain('affected');
  });
  it('uses the singular for one row', () => {
    expect(describeCount({ ...update, rows_affected: 1 })).toBe('1 row affected');
    expect(describeCount({ ...update, columns: ['a'], rows: [['1']] })).toBe('1 row');
  });
  it('joins time, count and the export note', () => {
    const line = describeRun({ elapsedMs: 15, set: update, exported: { rows: 2, path: 'a.csv' } });
    expect(line.startsWith('15 ms · ')).toBe(true);
    expect(line).toContain('a.csv');
  });
});
