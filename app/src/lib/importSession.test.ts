import { describe, expect, it } from 'vitest';
import { ImportSession, type ImportApi } from './importSession.svelte';
import type { ImportPreview, ImportRequest } from './types';

const preview = (over: Partial<ImportPreview> = {}): ImportPreview => ({
  sheets: [],
  delimiter: ';',
  encoding: 'utf8',
  columns: [],
  headers: ['id', 'nome'],
  mapping: ['id', null],
  targets: ['id'],
  rows: [['1']],
  total_rows: 1,
  problems: [],
  ...over,
});

class FakeImportApi implements ImportApi {
  requests: ImportRequest[] = [];
  cancelled: string[] = [];
  answer = preview();
  failure = '';
  async importPreview(request: ImportRequest) {
    this.requests.push(request);
    return this.answer;
  }
  async importRun() {
    if (this.failure) throw this.failure;
    return 7;
  }
  async importCancel(id: string) {
    this.cancelled.push(id);
  }
}

const target = { server_id: 's', database: 'd', schema: 'p', table: 't' };
const open = (api = new FakeImportApi(), locale = 'pt-BR') =>
  new ImportSession(api, target, '/tmp/a.csv', locale);

describe('ImportSession', () => {
  it('starts with Brazilian or ISO values according to the language', () => {
    expect(open().request.format).toMatchObject({ date_order: 'day_month_year', decimal: ',' });
    expect(open(new FakeImportApi(), 'en').request.format).toMatchObject({ date_order: 'iso' });
  });

  it('remaps one column and forgets the mapping when the file is read differently', async () => {
    const api = new FakeImportApi();
    const session = open(api);
    await session.refresh();
    await session.map(1, 'name');
    expect(api.requests.at(-1)?.mapping).toEqual(['id', 'name']);
    await session.setFile({ delimiter: ',' });
    expect(api.requests.at(-1)).toMatchObject({ delimiter: ',', mapping: null });
  });

  it('does not run while there are problems', async () => {
    const api = new FakeImportApi();
    api.answer = preview({ problems: ['line 2'] });
    const session = open(api);
    await session.refresh();
    await session.run();
    expect(session.imported).toBeNull();
  });

  it('reports the inserted rows or the server error', async () => {
    const api = new FakeImportApi();
    const session = open(api);
    await session.refresh();
    await session.run();
    expect(session.imported).toBe(7);
    api.failure = 'file line 3: boom';
    await session.run();
    expect(session.error).toBe('file line 3: boom');
    expect(session.running).toBe('');
  });
});
