import { describe, expect, it } from 'vitest';
import { asksNewQuery } from './newTabShortcut';

const press = (over: Partial<KeyboardEvent>) =>
  ({
    key: 'n',
    ctrlKey: true,
    metaKey: false,
    shiftKey: false,
    altKey: false,
    defaultPrevented: false,
    ...over,
  }) as KeyboardEvent;

describe('asksNewQuery', () => {
  it('takes Ctrl+N and Cmd+N', () => {
    expect(asksNewQuery(press({}))).toBe(true);
    expect(asksNewQuery(press({ ctrlKey: false, metaKey: true, key: 'N' }))).toBe(true);
  });
  it('ignores other chords and keys already handled', () => {
    for (const other of [
      { ctrlKey: false },
      { shiftKey: true },
      { altKey: true },
      { key: 'm' },
      { defaultPrevented: true },
    ]) {
      expect(asksNewQuery(press(other))).toBe(false);
    }
  });
});
