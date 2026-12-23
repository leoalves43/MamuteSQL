import { describe, expect, it } from 'vitest';
import { DetailSession, type DetailSessionApi } from './detailSession';
import type { QueryOutcome } from './types';

const OUTCOME: QueryOutcome = { sets: [], elapsed_ms: 1, filter_refusal: null };

class FakeSessionApi implements DetailSessionApi {
  log: string[] = [];
  private opened = 0;
  gate: Promise<void> = Promise.resolve();
  async openSession() {
    const id = `s${++this.opened}`;
    this.log.push(`open ${id}`);
    return id;
  }
  async closeSession(id: string) {
    this.log.push(`close ${id}`);
  }
  async cancelQuery(id: string) {
    this.log.push(`cancel ${id}`);
  }
  async runQuery(id: string, sql: string) {
    this.log.push(`run ${id} ${sql}`);
    await this.gate;
    return OUTCOME;
  }
}

const settle = () => new Promise((resolve) => setTimeout(resolve));

function setup() {
  const api = new FakeSessionApi();
  return { api, session: new DetailSession(api, 'server', 'db') };
}

describe('DetailSession', () => {
  it('opens once and keeps an idle connection', async () => {
    const { api, session } = setup();
    await session.run('a');
    session.abandon();
    await session.run('b');
    expect(api.log).toEqual(['open s1', 'run s1 a', 'run s1 b']);
  });

  it('cancels and drops a busy connection, then opens another', async () => {
    const { api, session } = setup();
    let release = () => {};
    api.gate = new Promise<void>((resolve) => (release = resolve));
    const slow = session.run('slow');
    await settle();
    session.abandon();
    api.gate = Promise.resolve();
    await session.run('next');
    release();
    await slow;
    expect(api.log).toContain('cancel s1');
    expect(api.log).toContain('close s1');
    expect(api.log).toContain('run s2 next');
    expect(api.log).not.toContain('cancel s2');
  });

  it('never sends a query abandoned while the connection was opening', async () => {
    const { api, session } = setup();
    const wasted = session.run('old');
    session.abandon();
    await expect(wasted).rejects.toThrow('abandoned old');
    expect(api.log).not.toContain('run s1 old');
  });

  it('dispose closes an idle connection without cancelling', async () => {
    const { api, session } = setup();
    await session.run('a');
    session.dispose();
    await settle();
    expect(api.log.slice(-1)).toEqual(['close s1']);
    expect(api.log).not.toContain('cancel s1');
  });
});
