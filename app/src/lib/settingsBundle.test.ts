import { describe, expect, it } from 'vitest';
import { applyPreferences, buildBundle, parseBundle, planImport } from './settingsBundle';
import type { ServerEntry } from './types';

const server = (id: string): ServerEntry =>
  ({ id, host: 'h', port: 5432, user: 'u', databases: [] }) as unknown as ServerEntry;

class FakeStorage {
  items = new Map<string, string>();
  getItem(key: string): string | null {
    return this.items.get(key) ?? null;
  }
  setItem(key: string, value: string): void {
    this.items.set(key, value);
  }
}

describe('buildBundle', () => {
  it('takes only transferable keys that are set, and the servers', () => {
    const store = new FakeStorage();
    store.setItem('mamutesql.locale', 'pt-BR');
    store.setItem('unrelated', 'x');
    const bundle = buildBundle(store, [server('a')]);
    expect(bundle.preferences).toEqual({ 'mamutesql.locale': 'pt-BR' });
    expect(bundle.servers).toHaveLength(1);
  });
});

describe('parseBundle', () => {
  it('round-trips a built bundle', () => {
    const store = new FakeStorage();
    store.setItem('mamutesql.keybindings', '{"run":"F5"}');
    const built = buildBundle(store, [server('a')]);
    expect(parseBundle(JSON.stringify(built))).toEqual(built);
  });
  it('drops unknown keys, non-string values and malformed servers', () => {
    const text = JSON.stringify({
      app: 'mamutesql',
      version: 1,
      preferences: { 'mamutesql.locale': 'en', evil: 'x', 'mamutesql.queryBook': 5 },
      servers: [server('ok'), { id: 1 }, null],
    });
    const parsed = parseBundle(text);
    expect(parsed.preferences).toEqual({ 'mamutesql.locale': 'en' });
    expect(parsed.servers.map((s) => s.id)).toEqual(['ok']);
  });
  it('names the offending value for foreign files, bad versions and non-JSON', () => {
    expect(() => parseBundle('{"app":"other"}')).toThrow('"other"');
    expect(() => parseBundle('{"app":"mamutesql","version":9}')).toThrow('9');
    expect(() => parseBundle('hello there')).toThrow('hello there');
  });
});

describe('planImport and applyPreferences', () => {
  it('keeps existing servers and counts what it skipped', () => {
    const bundle = parseBundle(
      JSON.stringify({
        app: 'mamutesql',
        version: 1,
        preferences: {},
        servers: [server('a'), server('b')],
      }),
    );
    const plan = planImport(bundle, [server('a')]);
    expect(plan.newServers.map((s) => s.id)).toEqual(['b']);
    expect(plan.skippedServers).toBe(1);
  });
  it('writes preferences', () => {
    const store = new FakeStorage();
    applyPreferences(store, { 'mamutesql.locale': 'en' });
    expect(store.getItem('mamutesql.locale')).toBe('en');
  });
});
