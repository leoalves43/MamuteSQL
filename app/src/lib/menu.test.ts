import { describe, expect, it } from 'vitest';
import { nextEnabled, placeMenu, type MenuEntry } from './menu';

const item = (id: string, disabled = false): MenuEntry => ({
  kind: 'item',
  id,
  label: id,
  disabled,
  onselect: () => {},
});
const entries: MenuEntry[] = [
  { kind: 'heading', label: 'h' },
  item('a'),
  { kind: 'separator' },
  item('b', true),
  item('c'),
];

describe('nextEnabled', () => {
  it('skips headings, separators and disabled items, wrapping at both ends', () => {
    expect(nextEnabled(entries, -1, 1)).toBe(1);
    expect(nextEnabled(entries, 1, 1)).toBe(4);
    expect(nextEnabled(entries, 4, 1)).toBe(1);
    expect(nextEnabled(entries, 1, -1)).toBe(4);
    expect(nextEnabled(entries, -1, -1)).toBe(4);
  });
  it('returns -1 when nothing can be focused', () => {
    expect(nextEnabled([{ kind: 'separator' }, item('x', true)], -1, 1)).toBe(-1);
    expect(nextEnabled([], -1, 1)).toBe(-1);
  });
});

describe('placeMenu', () => {
  const viewport = { width: 1000, height: 600 };
  const size = { width: 200, height: 150 };
  it('opens below and left-aligned by default', () => {
    const anchor = { left: 100, right: 140, top: 10, bottom: 40 };
    expect(placeMenu(anchor, size, viewport, 'start')).toEqual({ left: 100, top: 40 });
  });
  it('aligns to the right edge of the trigger when asked', () => {
    const anchor = { left: 500, right: 540, top: 10, bottom: 40 };
    expect(placeMenu(anchor, size, viewport, 'end').left).toBe(340);
  });
  it('shifts left at the viewport edge and flips above when there is no room below', () => {
    const anchor = { left: 950, right: 990, top: 520, bottom: 550 };
    expect(placeMenu(anchor, size, viewport, 'start')).toEqual({ left: 800, top: 370 });
  });
});
