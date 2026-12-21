import { describe, expect, it } from 'vitest';
import { ColumnForm, DropColumnForm, type ColumnBackend } from './columnForm.svelte';
import type { ColumnChange, ColumnDef } from './types';

class FakeColumns implements ColumnBackend {
  applied: ColumnChange[] = [];
  failure: string | null = null;
  script = async (change: ColumnChange) => ({ sql: change.action, notes: [] });
  dependents = async (column: string) => [{ name: `${column}_idx`, definition: 'CREATE INDEX' }];
  apply = async (change: ColumnChange) => {
    if (this.failure) throw this.failure;
    this.applied.push(change);
  };
}

const total: ColumnDef = {
  name: 'total',
  type_name: 'numeric',
  not_null: true,
  default: '0',
  identity: null,
  generated: null,
};

describe('new column', () => {
  it('previews, then adds what was typed', async () => {
    const backend = new FakeColumns();
    const form = new ColumnForm(backend, 'pedidos', false);
    Object.assign(form, { name: ' total ', typeName: 'numeric', defaultValue: ' ' });
    await form.refresh();
    expect(await form.run()).toBe(true);
    expect(backend.applied[0]).toMatchObject({
      action: 'add',
      column: { name: 'total', not_null: false, default: null },
    });
  });

  it('has nothing to run without name and type', async () => {
    const form = new ColumnForm(new FakeColumns(), 'pedidos', false);
    await form.refresh();
    expect(form.canRun).toBe(false);
  });

  it('asks for the table name on production', async () => {
    const form = new ColumnForm(new FakeColumns(), 'pedidos', true);
    expect(form.confirmWith).toBe('pedidos');
  });
});

describe('change column', () => {
  it('starts with the current values and names the column it changes', async () => {
    const backend = new FakeColumns();
    const form = new ColumnForm(backend, 'pedidos', true, total);
    expect(form.column()).toEqual(total);
    form.name = 'valor';
    await form.refresh();
    expect(form.canRun).toBe(false);
    form.typed = 'total';
    backend.failure = 'view depends on it';
    expect(await form.run()).toBe(false);
    expect(form.error).toBe('view depends on it');
    expect(form.change()).toMatchObject({ action: 'change', original: 'total' });
  });
});

describe('drop column', () => {
  it('lists what goes along and needs the column name', async () => {
    const backend = new FakeColumns();
    const form = new DropColumnForm(backend, 'total');
    await form.load();
    expect(form.dependents?.map((d) => d.name)).toEqual(['total_idx']);
    expect(await form.run()).toBe(false);
    form.typed = 'total';
    expect(await form.run()).toBe(true);
    expect(backend.applied).toEqual([{ action: 'drop', original: 'total' }]);
  });
});
