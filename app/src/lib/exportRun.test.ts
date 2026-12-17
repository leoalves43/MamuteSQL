import { describe, expect, it } from 'vitest';
import { defaultChoice } from './exportFormat';
import { exportRun, type ExportRequest } from './exportRun';
import { emptyFilter } from './resultFilter';
import type { Finding } from './types';

class FakeExportApi {
  findings: Finding[] = [];
  path: string | null = '/tmp/a.xlsx';
  exported: unknown[][] = [];
  async checkSql() {
    return this.findings;
  }
  async pickSavePath() {
    return this.path;
  }
  async exportQuery(...args: unknown[]) {
    this.exported.push(args);
    return { rows: 1, path: '/tmp/a.xlsx' };
  }
}

const request = (over: Partial<ExportRequest> = {}): ExportRequest => ({
  session: async () => 'session-1',
  sql: 'select 1',
  prefix: ':',
  values: {},
  filter: emptyFilter(),
  title: 'geo',
  choice: { ...defaultChoice },
  rerunRefusal: 'no',
  ...over,
});

describe('exportRun', () => {
  it('sends the active filter, and none when nothing is filtered', async () => {
    const api = new FakeExportApi();
    await exportRun(api, request());
    await exportRun(api, request({ filter: { ...emptyFilter(), condition: 'id = 1' } }));
    expect(api.exported[0]?.[6]).toBeUndefined();
    expect(api.exported[1]?.[6]).toMatchObject({ condition: 'id = 1' });
  });

  it('refuses a statement that changes data and does nothing without a file', async () => {
    const api = new FakeExportApi();
    api.findings = [{} as Finding];
    await expect(exportRun(api, request())).rejects.toBe('no');
    api.findings = [];
    api.path = null;
    expect(await exportRun(api, request())).toBeNull();
    expect(api.exported).toHaveLength(0);
  });
});
