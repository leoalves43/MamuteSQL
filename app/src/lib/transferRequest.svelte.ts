// Which backup or restore dialog is open. Menus anywhere in the sidebar ask through here.
import type { ServerEntry } from './types';

export interface TransferRequest {
  kind: 'backup' | 'restore';
  server: ServerEntry;
  database: string;
  /** Set when asked from a schema: the backup starts with only it ticked. */
  schema: string | null;
}

export const transfer = $state<{ request: TransferRequest | null }>({ request: null });

export function askBackup(server: ServerEntry, database: string, schema: string | null = null) {
  transfer.request = { kind: 'backup', server, database, schema };
}

export function askRestore(server: ServerEntry, database: string) {
  transfer.request = { kind: 'restore', server, database, schema: null };
}
