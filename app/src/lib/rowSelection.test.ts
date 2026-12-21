import { describe, expect, it } from 'vitest';
import type { Row } from './gridView';
import { noSelection, selectRow } from './rowSelection';

const shown: Row[] = [['a'], ['b'], ['c'], ['d']];
const [a, b, c, d] = shown as [Row, Row, Row, Row];
const plain = { ctrl: false, shift: false };

describe('selectRow', () => {
  it('takes one row on a plain click and clears it on a second one', () => {
    const one = selectRow(noSelection, shown, b, plain);
    expect([...one.rows]).toEqual([b]);
    expect(selectRow(one, shown, b, plain).rows.size).toBe(0);
  });

  it('toggles with Ctrl and takes the range with Shift in either direction', () => {
    const one = selectRow(noSelection, shown, c, plain);
    const two = selectRow(one, shown, a, { ctrl: true, shift: false });
    expect([...two.rows]).toEqual([c, a]);
    expect([...selectRow(two, shown, a, { ctrl: true, shift: false }).rows]).toEqual([c]);
    expect([...selectRow(one, shown, d, { ctrl: false, shift: true }).rows]).toEqual([c, d]);
    expect([...selectRow(one, shown, a, { ctrl: false, shift: true }).rows]).toEqual([a, b, c]);
  });
});
