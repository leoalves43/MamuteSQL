import { describe, expect, it } from 'vitest';
import { clampWidth, loadWidth, saveWidth, SIDEBAR_KEY } from './sidebarWidth';

class FakeStore {
  items = new Map<string, string>();
  getItem = (key: string) => this.items.get(key) ?? null;
  setItem = (key: string, value: string) => void this.items.set(key, value);
}

describe('sidebar width', () => {
  it('stays between 200px and half the window', () => {
    expect(clampWidth(50, 1400)).toBe(200);
    expect(clampWidth(900, 1400)).toBe(700);
    expect(clampWidth(300.6, 1400)).toBe(301);
    expect(clampWidth(300, 300)).toBe(200);
  });

  it('starts at 280px and keeps what was chosen', () => {
    const store = new FakeStore();
    expect(loadWidth(store, 1400)).toBe(280);
    saveWidth(store, 420);
    expect(loadWidth(store, 1400)).toBe(420);
    store.setItem(SIDEBAR_KEY, 'junk');
    expect(loadWidth(store, 1400)).toBe(280);
  });
});
