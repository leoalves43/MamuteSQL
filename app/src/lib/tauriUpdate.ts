import type { UpdateBackend } from './appUpdate.svelte';

const RELEASES = 'https://github.com/leoalves43/MamuteSQL/releases/tag';
const CHECK_TIMEOUT_MS = 10_000;

export type DownloadEvent =
  | { event: 'Started'; data: { contentLength?: number } }
  | { event: 'Progress'; data: { chunkLength: number } }
  | { event: 'Finished' };

export interface PendingRelease {
  version: string;
  body?: string;
  downloadAndInstall(onEvent: (event: DownloadEvent) => void): Promise<void>;
}

/** What the Tauri updater and process plugins give, behind an interface of our own. */
export interface UpdaterPlugin {
  check(options: { timeout: number }): Promise<PendingRelease | null>;
  canSelfUpdate(): Promise<boolean>;
  relaunch(): Promise<void>;
}

/** `const backend = tauriUpdate({ check, relaunch, canSelfUpdate })` */
export function tauriUpdate(plugin: UpdaterPlugin): UpdateBackend {
  const find = () => plugin.check({ timeout: CHECK_TIMEOUT_MS });
  return {
    check: async () => {
      const release = await find();
      if (!release) return null;
      return {
        version: release.version,
        notes: release.body ?? '',
        canInstall: await plugin.canSelfUpdate(),
        url: `${RELEASES}/v${release.version}`,
      };
    },
    install: async (onProgress) => {
      const release = await find();
      if (!release) throw new Error('expected a newer release to install, found none');
      await release.downloadAndInstall(progressReporter(onProgress));
      // On Windows the installer has already closed the app and reopens it itself.
      await plugin.relaunch();
    },
  };
}

function progressReporter(onProgress: (fraction: number | null) => void) {
  let total = 0;
  let received = 0;
  return (event: DownloadEvent) => {
    if (event.event === 'Started') total = event.data.contentLength ?? 0;
    if (event.event !== 'Progress') return;
    received += event.data.chunkLength;
    onProgress(total ? Math.min(received / total, 1) : null);
  };
}
