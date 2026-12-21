import { describe, expect, it } from 'vitest';
import { tauriUpdate, type DownloadEvent, type UpdaterPlugin } from './tauriUpdate';

class FakeUpdaterPlugin implements UpdaterPlugin {
  version: string | null = '1.3.0';
  total: number | undefined = 200;
  relaunched = 0;
  async check() {
    if (!this.version) return null;
    return {
      version: this.version,
      downloadAndInstall: async (onEvent: (event: DownloadEvent) => void) => {
        onEvent({ event: 'Started', data: { contentLength: this.total } });
        onEvent({ event: 'Progress', data: { chunkLength: 50 } });
        onEvent({ event: 'Progress', data: { chunkLength: 150 } });
        onEvent({ event: 'Finished' });
      },
    };
  }
  async canSelfUpdate() {
    return false;
  }
  async relaunch() {
    this.relaunched += 1;
  }
}

describe('tauriUpdate', () => {
  it('describes the newer release with a link to it', async () => {
    const plugin = new FakeUpdaterPlugin();
    expect(await tauriUpdate(plugin).check()).toEqual({
      version: '1.3.0',
      notes: '',
      canInstall: false,
      url: 'https://github.com/leoalves43/MamuteSQL/releases/tag/v1.3.0',
    });
    plugin.version = null;
    expect(await tauriUpdate(plugin).check()).toBeNull();
  });

  it('reports the downloaded fraction, unknown without a size, then relaunches', async () => {
    const plugin = new FakeUpdaterPlugin();
    const seen: (number | null)[] = [];
    await tauriUpdate(plugin).install((fraction) => seen.push(fraction));
    plugin.total = undefined;
    await tauriUpdate(plugin).install((fraction) => seen.push(fraction));
    expect([seen, plugin.relaunched]).toEqual([[0.25, 1, null, null], 2]);
  });
});
