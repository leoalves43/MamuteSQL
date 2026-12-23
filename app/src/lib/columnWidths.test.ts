import { describe, expect, it } from 'vitest';
import {
  columnAt,
  ColumnWidths,
  DEFAULT_WIDTH,
  fittedWidth,
  MAX_WIDTH,
  MIN_WIDTH,
} from './columnWidths.svelte';

const tenPerLetter = (text: string) => text.length * 10;

describe('fittedWidth', () => {
  it('fits the longest value, however late it comes', () => {
    const values = [...Array<string>(100).fill('ab'), 'x'.repeat(30)];
    expect(fittedWidth('id', values, tenPerLetter)).toBe(318);
  });

  it('fits the name with its controls, the longest line and NULL', () => {
    expect(fittedWidth('description', ['a'], tenPerLetter)).toBe(158);
    expect(fittedWidth('a', ['short\n' + 'y'.repeat(20)], tenPerLetter)).toBe(218);
    expect(fittedWidth('', [null], tenPerLetter)).toBe(58);
  });

  it('stays within the limits', () => {
    expect(fittedWidth('', [], () => 0)).toBe(48);
    expect(fittedWidth('a', ['z'.repeat(9000)], tenPerLetter)).toBe(MAX_WIDTH);
  });
});

describe('columnAt', () => {
  it('finds the column under a point', () => {
    const at = (x: number) => columnAt(x, [100, 50], 56);
    expect([at(10), at(56), at(155), at(156), at(206)]).toEqual([null, 0, 0, 1, null]);
  });
});

describe('ColumnWidths', () => {
  it('keeps the chosen widths while the columns are the same', () => {
    const widths = new ColumnWidths();
    widths.set(['a', 'b'], 1, 300);
    widths.set(['a', 'b'], 0, 1);
    expect(widths.of(['a', 'b'])).toEqual([MIN_WIDTH, 300]);
    expect(widths.of(['c'])).toEqual([DEFAULT_WIDTH]);
  });
});
