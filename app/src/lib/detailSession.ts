// Spec 023: the detail panel's own connection, so cancelling never reaches the tab's queries.
import type { Api } from './api';
import type { QueryOutcome } from './types';

export type DetailSessionApi = Pick<
  Api,
  'openSession' | 'closeSession' | 'cancelQuery' | 'runQuery'
>;

export class DetailSession {
  private opening: Promise<string> | null = null;
  private busy = 0;

  constructor(
    private readonly api: DetailSessionApi,
    private readonly serverId: string,
    private readonly database: string,
  ) {}

  /** Runs on the panel's connection, opening it on first use. `await session.run('SELECT 1')`. */
  async run(sql: string): Promise<QueryOutcome> {
    const mine = (this.opening ??= this.open());
    this.busy += 1;
    try {
      const id = await mine;
      if (mine !== this.opening) throw new Error(`expected a wanted query, got abandoned ${sql}`);
      return await this.api.runQuery(id, sql, ':', {}, undefined, 'grid');
    } finally {
      if (mine === this.opening) this.busy -= 1;
    }
  }

  /** Cancels what is running and drops that connection; an idle one is kept for the next row. */
  abandon(): void {
    if (this.busy > 0) this.dispose();
  }

  dispose(): void {
    const old = this.opening;
    if (!old) return;
    const running = this.busy > 0;
    this.opening = null;
    this.busy = 0;
    // Nobody waits for an abandoned connection, and failing to close it is not the owner's concern.
    void this.close(old, running).catch(() => {});
  }

  private open(): Promise<string> {
    const opening = this.api.openSession(this.serverId, this.database);
    opening.catch(() => {
      if (this.opening === opening) this.opening = null;
    });
    return opening;
  }

  private async close(session: Promise<string>, running: boolean): Promise<void> {
    const id = await session;
    if (running) await this.api.cancelQuery(id);
    await this.api.closeSession(id);
  }
}
