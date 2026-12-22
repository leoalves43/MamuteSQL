import { describe, expect, it } from 'vitest';
import {
  asText,
  KEPT,
  matches,
  noFilter,
  SqlMonitorView,
  type MonitorBackend,
} from './sqlMonitor.svelte';
import type { SqlEntry } from './types';

const entry = (id: number, extra: Partial<SqlEntry> = {}): SqlEntry => ({
  id,
  at_ms: 1_700_000_000_000 + id,
  connection: 'u@h:5432/db',
  origin: 'editor',
  duration_ms: 3,
  rows: 1,
  sql: `select ${id}`,
  error: null,
  slow: false,
  ...extra,
});

class FakeMonitorBackend implements MonitorBackend {
  push: (entry: SqlEntry) => void = () => {};
  started = 0;
  stopped = 0;
  failStart = false;
  async start(onEntry: (entry: SqlEntry) => void) {
    if (this.failStart) throw 'no channel';
    this.started++;
    this.push = onEntry;
  }
  async stop() {
    this.stopped++;
  }
}

async function opened() {
  const backend = new FakeMonitorBackend();
  const view = new SqlMonitorView(backend);
  await view.open();
  return { backend, view };
}

describe('SqlMonitorView', () => {
  it('lists commands as they arrive and keeps only the last thousand', async () => {
    const { backend, view } = await opened();
    for (let id = 1; id <= KEPT + 3; id++) backend.push(entry(id));
    expect(view.entries).toHaveLength(KEPT);
    expect(view.entries[0]?.id).toBe(4);
  });

  it('pause holds new commands and resume shows them all', async () => {
    const { backend, view } = await opened();
    backend.push(entry(1));
    view.togglePause();
    backend.push(entry(2));
    backend.push(entry(3));
    expect(view.entries.map((e) => e.id)).toEqual([1]);
    view.togglePause();
    expect(view.entries.map((e) => e.id)).toEqual([1, 2, 3]);
  });

  it('filters hide commands without losing them', async () => {
    const { backend, view } = await opened();
    backend.push(entry(1));
    backend.push(entry(2, { error: 'boom', origin: 'grid' }));
    view.filter.onlyErrors = true;
    expect(view.visible.map((e) => e.id)).toEqual([2]);
    view.filter = { ...noFilter };
    expect(view.visible).toHaveLength(2);
  });

  it('clear empties the list, also what was held while paused', async () => {
    const { backend, view } = await opened();
    view.togglePause();
    backend.push(entry(1));
    view.clear();
    view.togglePause();
    expect(view.entries).toEqual([]);
  });

  it('a failure to start shows its message', async () => {
    const backend = new FakeMonitorBackend();
    backend.failStart = true;
    const view = new SqlMonitorView(backend);
    await view.open();
    expect(view.error).toBe('no channel');
  });

  it('closing stops the recording', async () => {
    const { backend, view } = await opened();
    await view.close();
    expect(backend.stopped).toBe(1);
  });

  it('lists the connections seen, once each', async () => {
    const { backend, view } = await opened();
    backend.push(entry(1));
    backend.push(entry(2, { connection: 'a@b:1/c' }));
    backend.push(entry(3));
    expect(view.connections).toEqual(['a@b:1/c', 'u@h:5432/db']);
  });
});

describe('matches and asText', () => {
  it('combines text (any case), connection and origin', () => {
    const found = entry(1, { sql: 'SELECT Name FROM users', origin: 'grid' });
    expect(matches(found, { ...noFilter, text: 'name from' })).toBe(true);
    expect(matches(found, { ...noFilter, text: 'name', origin: 'editor' })).toBe(false);
    expect(matches(found, { ...noFilter, connection: 'other' })).toBe(false);
  });

  it('copies each command with its time, duration and error', () => {
    const text = asText([entry(1), entry(2, { error: 'boom' })]);
    expect(text).toContain('u@h:5432/db (3 ms)\nselect 1');
    expect(text).toContain('select 2\n-- ERROR: boom');
  });
});
