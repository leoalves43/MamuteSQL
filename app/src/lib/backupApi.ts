// Spec 010: the backup and restore commands (app/src-tauri/src/backup_commands.rs).
import { Channel, invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

export interface ToolsStatus {
  folder: string;
  /** `server_version_num` of pg_dump; null when `problem` says why. */
  version: number | null;
  problem: string | null;
}

export interface JobTarget {
  job_id: string;
  server_id: string;
  database: string;
  tools_folder: string | null;
}

export interface DumpRequest {
  file: string;
  format: 'custom' | 'plain';
  content: 'everything' | 'structure_only' | 'data_only';
  /** Empty means the whole database. */
  schemas: string[];
}

export interface RestoreRequest {
  file: string;
  options: { clean: boolean; all_or_nothing: boolean };
  create_database: boolean;
}

type OnLine = (line: string) => void;

export interface TransferBackend {
  tools(folder: string | null): Promise<ToolsStatus>;
  backup(target: JobTarget, request: DumpRequest, onLine: OnLine): Promise<void>;
  restore(target: JobTarget, request: RestoreRequest, onLine: OnLine): Promise<{ errors: number }>;
  cancel(jobId: string): Promise<void>;
  pickRestoreFile(): Promise<string | null>;
  pickToolsFolder(): Promise<string | null>;
}

function output(onLine: OnLine): Channel<string> {
  const channel = new Channel<string>();
  channel.onmessage = onLine;
  return channel;
}

export const tauriTransfer: TransferBackend = {
  tools: (folder) => invoke('backup_tools', { folder }),
  backup: (target, request, onLine) =>
    invoke('run_backup', { target, request, output: output(onLine) }),
  restore: (target, request, onLine) =>
    invoke('run_restore', { target, request, output: output(onLine) }),
  cancel: (jobId) => invoke('cancel_job', { jobId }),
  pickRestoreFile: () =>
    open({ multiple: false, filters: [{ name: 'PostgreSQL', extensions: ['dump', 'sql'] }] }),
  pickToolsFolder: () => open({ directory: true }),
};

/** Browser stand-in; a file name with "fail" errors, so both endings can be seen. */
export const mockTransfer: TransferBackend = {
  async tools(folder) {
    return { folder: folder ?? '/usr/lib/MamuteSQL/pgtools', version: 190000, problem: null };
  },
  async backup(_target, request, onLine) {
    onLine('pg_dump: reading schemas');
    if (request.file.includes('fail')) throw 'pg_dump failed (mock)';
    onLine(`pg_dump: saving database to ${request.file}`);
  },
  async restore(_target, request, onLine) {
    onLine('pg_restore: creating TABLE public.orders');
    if (request.file.includes('fail')) throw 'psql failed (mock)';
    return { errors: 0 };
  },
  async cancel() {},
  async pickRestoreFile() {
    return '/tmp/loja.dump';
  },
  async pickToolsFolder() {
    return '/usr/lib/postgresql/17/bin';
  },
};
