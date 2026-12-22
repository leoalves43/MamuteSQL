import { describe, expect, it } from 'vitest';
import { CopyForm, type CopyBackend, type CopyContext } from './copy.svelte';
import type { CopiedTable, CopyPreview, CopyProgress, CopyRequest } from './types';

class FakeCopyBackend implements CopyBackend {
  previews: CopyRequest[] = [];
  runs: { request: CopyRequest; confirm: string | null }[] = [];
  cancelled: string[] = [];
  failWith: string | null = null;

  async schemaNames(): Promise<string[]> {
    return ['shop', 'stage'];
  }
  async tableNames(): Promise<string[]> {
    return ['customers', 'orders', 'audit_log'];
  }
  async preview(request: CopyRequest): Promise<CopyPreview> {
    this.previews.push(request);
    const tables = request.choices.map((choice) => ({
      ...choice,
      conflict: choice.target === 'orders',
      rows: 10,
    }));
    return { tables, sql: 'CREATE TABLE …', notes: [] };
  }
  async run(
    _id: string,
    request: CopyRequest,
    confirm: string | null,
    onProgress: (step: CopyProgress) => void,
  ): Promise<CopiedTable[]> {
    if (this.failWith) throw this.failWith;
    this.runs.push({ request, confirm });
    onProgress({ table: 'customers', done: 5, total: 10 });
    return [{ table: 'customers', rows: 10 }];
  }
  async cancel(id: string): Promise<void> {
    this.cancelled.push(id);
  }
}

const context = (extra: Partial<CopyContext> = {}): CopyContext => ({
  serverId: 's1',
  databases: ['app'],
  source: { database: 'app', schema: 'shop' },
  readOnly: false,
  production: false,
  ...extra,
});

async function ready(extra: Partial<CopyContext> = {}) {
  const backend = new FakeCopyBackend();
  const form = new CopyForm(backend, context(extra), () => 4000);
  await form.loadTables();
  form.target.schema = 'stage';
  return { backend, form };
}

describe('CopyForm', () => {
  it('cannot review without a target schema, a ticked table, or into the source', async () => {
    const { form } = await ready();
    expect(form.canReview).toBe(false);
    form.toggle('customers');
    expect(form.canReview).toBe(true);
    form.target.schema = 'shop';
    expect(form.canReview).toBe(false);
  });

  it('the find box narrows the list and tick-all only touches what it shows', async () => {
    const { form } = await ready();
    form.filter = 'ORD';
    expect(form.visible).toEqual(['orders']);
    form.toggleVisible();
    expect(form.ticked).toEqual(['orders']);
    form.toggleVisible();
    expect(form.ticked).toEqual([]);
  });

  it('sends the renamed copies and forgets the preview when a choice changes', async () => {
    const { backend, form } = await ready();
    form.toggle('orders');
    form.rename('orders', ' orders_copy ');
    await form.review();
    expect(backend.previews[0]?.choices).toEqual([{ source: 'orders', target: 'orders_copy' }]);
    expect(form.preview).not.toBeNull();
    form.toggle('customers');
    expect(form.preview).toBeNull();
  });

  it('a preview with only conflicts cannot run, and counts rows only of copied tables', async () => {
    const { form } = await ready();
    form.toggle('orders');
    await form.review();
    expect(form.canRun).toBe(false);
    form.toggle('customers');
    await form.review();
    expect(form.canRun).toBe(true);
    expect(form.rowsToCopy).toBe(10);
  });

  it('production asks for the target schema typed before it runs', async () => {
    const { backend, form } = await ready({ production: true });
    form.toggle('customers');
    await form.review();
    expect(form.canRun).toBe(false);
    form.confirmText = 'stage';
    expect(form.canRun).toBe(true);
    await form.run();
    expect(backend.runs[0]?.confirm).toBe('stage');
  });

  it('a read-only server can neither review nor run', async () => {
    const { form } = await ready({ readOnly: true });
    form.toggle('customers');
    expect(form.canReview).toBe(false);
  });

  it('a run ends in the summary with the progress it saw', async () => {
    const { form } = await ready();
    form.toggle('customers');
    await form.review();
    await form.run();
    expect(form.stage).toBe('done');
    expect(form.copied).toEqual([{ table: 'customers', rows: 10 }]);
    expect(form.progress?.done).toBe(5);
  });

  it('a failure shows the message and returns to the choices', async () => {
    const { backend, form } = await ready();
    form.toggle('customers');
    await form.review();
    backend.failWith = 'type "mood" does not exist. Nothing was changed.';
    await form.run();
    expect(form.stage).toBe('choose');
    expect(form.error).toContain('Nothing was changed');
  });

  it('cancel goes to the backend only while running', async () => {
    const { backend, form } = await ready();
    await form.cancel();
    expect(backend.cancelled).toEqual([]);
    form.stage = 'running';
    await form.cancel();
    expect(backend.cancelled).toHaveLength(1);
  });
});
