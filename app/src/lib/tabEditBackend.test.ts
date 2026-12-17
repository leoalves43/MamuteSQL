import { describe, expect, it } from 'vitest';
import { tabEditBackend } from './tabEditBackend';

class FakeEditApi {
  described: unknown[] = [];
  async editInfo(...args: unknown[]) {
    this.described = args;
    return { schema: 's', table: 't', columns: [], indexed_key: true, refusal: null };
  }
  async previewEdits() {
    return [];
  }
  async saveEdits() {}
}

class FakeTab {
  serverId = 's';
  database = 'd';
  prefix = ':';
  async session() {
    return 'session-1';
  }
  lastRun() {
    return { sql: 'select 1', values: {} };
  }
  async reload() {}
}

describe('tabEditBackend', () => {
  it('describes the statement on screen with the tab session', async () => {
    const fake = new FakeEditApi();
    await tabEditBackend(fake, new FakeTab()).describe();
    expect(fake.described).toEqual(['s', 'session-1', 'select 1', ':', {}]);
  });
});
