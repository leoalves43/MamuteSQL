import { describe, expect, it } from 'vitest';
import { ObjectChangeForm, type ObjectChangeBackend } from './objectChange.svelte';
import type { CatalogObject, ObjectRequest, Script } from './types';

const table: CatalogObject = { schema: 'geo', name: 'orders', kind: 'table' };

class FakeBackend implements ObjectChangeBackend {
  applied: ObjectRequest[] = [];
  blocking: string | null = null;
  failure = '';
  async signatures() {
    return ['a integer', 'a text'];
  }
  async script(): Promise<Script> {
    return { sql: 'DROP TABLE x;', notes: [] };
  }
  async dependents() {
    return this.blocking;
  }
  async apply(request: ObjectRequest) {
    if (this.failure) throw new Error(this.failure);
    this.applied.push(request);
  }
}

describe('ObjectChangeForm', () => {
  it('runs only after the preview, and reports the server error', async () => {
    const backend = new FakeBackend();
    const form = new ObjectChangeForm(backend, table, 'rename', false);
    form.newName = 'sales';
    expect(await form.run()).toBe(false);
    await form.refresh();
    backend.failure = 'already exists';
    expect(await form.run()).toBe(false);
    expect(form.error).toContain('already exists');
    backend.failure = '';
    expect(await form.run()).toBe(true);
    expect(backend.applied[0]?.change).toEqual({
      action: 'rename',
      new_name: 'sales',
      signature: null,
    });
  });

  it('has no preview while the name is not usable', async () => {
    const form = new ObjectChangeForm(new FakeBackend(), table, 'rename', false);
    await form.refresh();
    expect(form.nameProblem).not.toBe('');
    expect(form.script).toBeNull();
  });

  it('blocks a drop with dependents until cascade is chosen', async () => {
    const backend = new FakeBackend();
    backend.blocking = 'view v depends on table orders';
    const form = new ObjectChangeForm(backend, table, 'drop', false);
    await form.refresh();
    expect(form.canRun).toBe(false);
    form.cascade = true;
    await form.refresh();
    expect(form.canRun).toBe(true);
  });

  it('asks for the typed name to drop on production', async () => {
    const form = new ObjectChangeForm(new FakeBackend(), table, 'drop', true);
    await form.refresh();
    expect(form.canRun).toBe(false);
    form.typed = 'orders';
    expect(form.canRun).toBe(true);
  });

  it('lists signatures for routines that are renamed or dropped, not copied', async () => {
    const routine: CatalogObject = { schema: 's', name: 'f', kind: 'function' };
    const copying = new ObjectChangeForm(new FakeBackend(), routine, 'duplicate', false);
    await copying.loadSignatures();
    expect(copying.signatures).toEqual([]);
    const dropping = new ObjectChangeForm(new FakeBackend(), routine, 'drop', false);
    await dropping.loadSignatures();
    expect(dropping.signatures).toHaveLength(2);
  });
});
