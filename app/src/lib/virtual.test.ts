import { describe, expect, it } from 'vitest';
import { visibleRange } from './virtual';

describe('visibleRange', () => {
  it('starts at zero with overscan only below', () => {
    expect(visibleRange(0, 240, 24, 1000, 5)).toEqual({ start: 0, end: 15 });
  });

  it('follows the scroll position', () => {
    expect(visibleRange(2400, 240, 24, 1000, 5)).toEqual({ start: 95, end: 115 });
  });

  it('never goes past the data, even with 100k rows scrolled to the end', () => {
    expect(visibleRange(2_399_900, 240, 24, 100_000, 5).end).toBe(100_000);
    expect(visibleRange(0, 240, 24, 3, 5)).toEqual({ start: 0, end: 3 });
  });

  it('treats negative scroll (elastic bounce) as zero', () => {
    expect(visibleRange(-50, 240, 24, 100, 0).start).toBe(0);
  });
});
