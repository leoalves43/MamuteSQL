import { describe, expect, it } from 'vitest';
import {
  DEFAULT_KEYBINDINGS,
  keyLabel,
  parseKeyLabel,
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

describe('run shortcut', () => {
  it('defaults to F9 and validates as a binding', () => {
    expect(DEFAULT_KEYBINDINGS.run).toBe('F9');
    expect(() => validateKeybindings(DEFAULT_KEYBINDINGS)).not.toThrow();
  });
  it('formats with Ctrl+Shift+F, since Ctrl+Alt+L locks the screen on Linux desktops', () => {
    expect(keyLabel(DEFAULT_KEYBINDINGS.format)).toBe('Ctrl+Shift+F');
  });
  it('shows Mod as Ctrl in the hint', () => {
    expect(keyLabel('F9')).toBe('F9');
    expect(keyLabel('Mod-Enter')).toBe('Ctrl+Enter');
    expect(keyLabel('Mod-Alt-l')).toBe('Ctrl+Alt+L');
  });
});

describe('parseKeyLabel', () => {
  it('turns what people type into editor syntax and round-trips with keyLabel', () => {
    expect(parseKeyLabel('Ctrl+Alt+L')).toBe('Mod-Alt-l');
    expect(parseKeyLabel(' ctrl+Enter ')).toBe('Mod-Enter');
    expect(parseKeyLabel('F9')).toBe('F9');
    expect(parseKeyLabel('Mod-Enter')).toBe('Mod-Enter');
    expect(keyLabel(parseKeyLabel('Ctrl+Shift+F5'))).toBe('Ctrl+Shift+F5');
  });
});
