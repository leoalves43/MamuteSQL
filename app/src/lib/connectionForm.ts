import type { Environment, ProbeRequest, ServerEntry, SslMode } from './types';

export interface DatabaseChoice {
  name: string;
  selected: boolean;
  alias: string;
}

export interface ConnectionForm {
  id: string;
  alias: string;
  host: string;
  port: string;
  user: string;
  password: string;
  sslMode: SslMode;
  environment: Environment;
  readOnly: boolean;
  databases: DatabaseChoice[];
}

export const DEFAULT_PORT = '5432';

export function emptyForm(id: string): ConnectionForm {
  return {
    id,
    alias: '',
    host: '',
    port: DEFAULT_PORT,
    user: '',
    password: '',
    sslMode: 'prefer',
    environment: 'dev',
    readOnly: false,
    databases: [],
  };
}

export function formFromServer(server: ServerEntry): ConnectionForm {
  return {
    id: server.id,
    alias: server.alias ?? '',
    host: server.host,
    port: String(server.port),
    user: server.user,
    password: '',
    sslMode: server.ssl_mode,
    environment: server.environment,
    readOnly: server.read_only,
    databases: server.databases.map((db) => ({
      name: db.name,
      selected: true,
      alias: db.alias ?? '',
    })),
  };
}

/** Name shown in the UI: the alias, or the host when none was set. */
export function serverLabel(server: Pick<ServerEntry, 'alias' | 'host'>): string {
  return server.alias?.trim() || server.host;
}

export function databaseLabel(db: { name: string; alias?: string }): string {
  return db.alias?.trim() || db.name;
}

export function validateForm(form: ConnectionForm): string[] {
  const problems: string[] = [];
  if (!form.host.trim()) problems.push('Host is empty; expected a name or IP address.');
  if (!form.user.trim()) problems.push('User is empty; expected a role name.');
  const port = Number(form.port);
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    problems.push(`Port "${form.port}" is invalid; expected a number from 1 to 65535.`);
  }
  if (!form.databases.some((db) => db.selected)) {
    problems.push('No database selected; use "Load databases" and tick at least one.');
  }
  return problems;
}

export function buildServer(form: ConnectionForm): ServerEntry {
  return {
    id: form.id,
    alias: form.alias.trim() || undefined,
    host: form.host.trim(),
    port: Number(form.port),
    user: form.user.trim(),
    ssl_mode: form.sslMode,
    environment: form.environment,
    read_only: form.readOnly,
    databases: form.databases
      .filter((db) => db.selected)
      .map((db) => ({ name: db.name, alias: db.alias.trim() || undefined, schemas: [] })),
  };
}

export function buildProbe(form: ConnectionForm, isSaved: boolean): ProbeRequest {
  return {
    server_id: isSaved ? form.id : undefined,
    host: form.host.trim(),
    port: Number(form.port),
    user: form.user.trim(),
    ssl_mode: form.sslMode,
    password: form.password || undefined,
  };
}

/** Lists every discovered database; keeps the user's earlier ticks and aliases. */
export function mergeDiscovered(current: DatabaseChoice[], discovered: string[]): DatabaseChoice[] {
  const known = new Map(current.map((db) => [db.name, db]));
  return discovered.map((name) => known.get(name) ?? { name, selected: false, alias: '' });
}
