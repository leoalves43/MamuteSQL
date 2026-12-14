// Typed wrappers over the Tauri commands (see app/src-tauri/src/commands.rs).
import { invoke } from '@tauri-apps/api/core';
import { mockApi } from './mock';
import type { ProbeRequest, ProbeResult, ServerEntry } from './types';

export interface Api {
  listServers(): Promise<ServerEntry[]>;
  saveServer(server: ServerEntry, password?: string): Promise<void>;
  deleteServer(id: string): Promise<void>;
  probeServer(request: ProbeRequest): Promise<ProbeResult>;
}

const tauriApi: Api = {
  listServers: () => invoke('list_servers'),
  saveServer: (server, password) => invoke('save_server', { server, password }),
  deleteServer: (id) => invoke('delete_server', { id }),
  probeServer: (request) => invoke('probe_server', { request }),
};

const insideTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export const api: Api = insideTauri ? tauriApi : mockApi;
