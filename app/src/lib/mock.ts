// In-memory stand-in for the Rust side so the UI can be developed and tested in a plain browser.
import type { ProbeRequest, ProbeResult, ServerEntry } from './types';

const servers: ServerEntry[] = [];

export const mockApi = {
  async listServers(): Promise<ServerEntry[]> {
    return structuredClone(servers);
  },
  async saveServer(server: ServerEntry): Promise<void> {
    const at = servers.findIndex((s) => s.id === server.id);
    if (at >= 0) servers[at] = structuredClone(server);
    else servers.push(structuredClone(server));
  },
  async deleteServer(id: string): Promise<void> {
    const at = servers.findIndex((s) => s.id === id);
    if (at >= 0) servers.splice(at, 1);
  },
  async probeServer(request: ProbeRequest): Promise<ProbeResult> {
    if (request.host === 'fail') throw 'connect failed: connection refused (mock)';
    return { version: '9.6.22', databases: ['postgres', 'geosiap', 'reports'] };
  },
};
