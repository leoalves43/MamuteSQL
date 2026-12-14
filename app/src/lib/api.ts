// Typed wrappers over the Tauri commands (see app/src-tauri/src/commands.rs).
import { invoke } from '@tauri-apps/api/core';
import { mockApi } from './mock';
import type { ParamValue, ProbeRequest, ProbeResult, QueryOutcome, ServerEntry } from './types';

export interface Api {
  listServers(): Promise<ServerEntry[]>;
  saveServer(server: ServerEntry, password?: string): Promise<void>;
  deleteServer(id: string): Promise<void>;
  probeServer(request: ProbeRequest): Promise<ProbeResult>;
  openSession(serverId: string, database: string): Promise<string>;
  closeSession(sessionId: string): Promise<void>;
  queryParams(sql: string, prefix: string): Promise<string[]>;
  runQuery(
    sessionId: string,
    sql: string,
    prefix: string,
    values: Record<string, ParamValue>,
  ): Promise<QueryOutcome>;
  cancelQuery(sessionId: string): Promise<void>;
}

const tauriApi: Api = {
  listServers: () => invoke('list_servers'),
  saveServer: (server, password) => invoke('save_server', { server, password }),
  deleteServer: (id) => invoke('delete_server', { id }),
  probeServer: (request) => invoke('probe_server', { request }),
  openSession: (serverId, database) => invoke('open_session', { serverId, database }),
  closeSession: (sessionId) => invoke('close_session', { sessionId }),
  queryParams: (sql, prefix) => invoke('query_params', { sql, prefix }),
  runQuery: (sessionId, sql, prefix, values) =>
    invoke('run_query', { sessionId, sql, prefix, values }),
  cancelQuery: (sessionId) => invoke('cancel_query', { sessionId }),
};

const insideTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export const api: Api = insideTauri ? tauriApi : mockApi;
