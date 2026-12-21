import { describe, expect, it } from 'vitest';
import { NewColumnForm, type ColumnBackend } from './newColumn.svelte';
import type { ColumnDef } from './types';

class FakeColumns implements ColumnBackend {
  added: ColumnDef[] = [];
  failure: string | null = null;
  script = async (column: ColumnDef) => ({ sql: `add ${column.name}`, notes: [] });
  add = async (column: ColumnDef) => {
    if (this.failure) throw this.failure;
    this.added.push(column);
  };
}

async function filled(backend: FakeColumns, production = false) {
  const form = new NewColumnForm(backend, 'pedidos', production);
  Object.assign(form, { name: ' total ', typeName: 'numeric', defaultValue: ' ' });
  await form.refresh();
  return form;
}

describe('new column', () => {
  it('previews, then adds what was typed', async () => {
    const backend = new FakeColumns();
    const form = await filled(backend);
    form.nullable = false;
    expect(form.script?.sql).toBe('add total');
    expect(await form.run()).toBe(true);
    expect(backend.added[0]).toMatchObject({ name: 'total', not_null: true, default: null });
  });

  it('has nothing to run without name and type', async () => {
    const form = new NewColumnForm(new FakeColumns(), 'pedidos', false);
    await form.refresh();
    expect(form.canRun).toBe(false);
  });

  it('asks for the table name on production and keeps the failure', async () => {
    const backend = new FakeColumns();
    const form = await filled(backend, true);
    expect(form.canRun).toBe(false);
    form.typed = 'pedidos';
    backend.failure = 'column contains null values';
    expect(await form.run()).toBe(false);
    expect(form.error).toBe('column contains null values');
  });
});
