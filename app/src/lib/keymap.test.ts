import { describe, expect, it } from 'vitest';
import {
  DEFAULT_KEYBINDINGS,
  loadKeybindings,
  saveKeybindings,
  validateKeybindings,
} from './keymap';

class FakeStorage {
  items = new Map<string, string>();
  getItem(key: string): string | null {
    return this.items.get(key) ?? null;
  }
  setItem(key: string, value: string): void {
    this.items.set(key, value);
  }
}

describe('keybindings', () => {
  it('defaults when nothing is stored', () => {
    expect(loadKeybindings(new FakeStorage())).toEqual(DEFAULT_KEYBINDINGS);
  });
  it('round-trips a saved mapping', () => {
    const store = new FakeStorage();
    saveKeybindings(store, { run: 'F5', format: 'Shift-Alt-f' });
    expect(loadKeybindings(store)).toEqual({ run: 'F5', format: 'Shift-Alt-f' });
  });
  it('rejects bad syntax and collisions with the offending value', () => {
    expect(() => validateKeybindings({ run: 'ctrl enter', format: 'F6' })).toThrow('"ctrl enter"');
    expect(() => validateKeybindings({ run: 'F5', format: 'F5' })).toThrow('"F5"');
  });
  it('falls back to defaults on corrupt storage', () => {
    const store = new FakeStorage();
    store.setItem('mamutesql.keybindings', '{bad');
    expect(loadKeybindings(store)).toEqual(DEFAULT_KEYBINDINGS);
  });
});
