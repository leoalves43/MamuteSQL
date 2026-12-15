import type { Environment, ProbeRequest, ServerEntry, SshTunnel, SslMode } from './types';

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
  useSsh: boolean;
  sshHost: string;
  sshPort: string;
  sshUser: string;
  sshKeyPath: string;
}

export const DEFAULT_PORT = '5432';
export const DEFAULT_SSH_PORT = '22';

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
    useSsh: false,
    sshHost: '',
    sshPort: DEFAULT_SSH_PORT,
    sshUser: '',
    sshKeyPath: '',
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
    useSsh: server.ssh !== undefined,
    sshHost: server.ssh?.host ?? '',
    sshPort: String(server.ssh?.port ?? DEFAULT_SSH_PORT),
    sshUser: server.ssh?.user ?? '',
    sshKeyPath: server.ssh?.key_path ?? '',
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
  if (form.useSsh) problems.push(...validateSsh(form));
  if (!form.databases.some((db) => db.selected)) {
    problems.push('No database selected; use "Load databases" and tick at least one.');
  }
  return problems;
}

function validateSsh(form: ConnectionForm): string[] {
  const problems: string[] = [];
  if (!form.sshHost.trim()) problems.push('SSH host is empty; expected the jump host name.');
  if (!form.sshUser.trim()) problems.push('SSH user is empty; expected a login name.');
  const port = Number(form.sshPort);
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    problems.push(`SSH port "${form.sshPort}" is invalid; expected a number from 1 to 65535.`);
  }
  return problems;
}

/** The tunnel the form describes, or undefined when it is switched off. */
export function buildSsh(form: ConnectionForm): SshTunnel | undefined {
  if (!form.useSsh) return undefined;
  return {
    host: form.sshHost.trim(),
    port: Number(form.sshPort),
    user: form.sshUser.trim(),
    key_path: form.sshKeyPath.trim() || undefined,
  };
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
    ssh: buildSsh(form),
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
    ssh: buildSsh(form),
  };
}

/** Lists every discovered database; keeps the user's earlier ticks and aliases. */
export function mergeDiscovered(current: DatabaseChoice[], discovered: string[]): DatabaseChoice[] {
  const known = new Map(current.map((db) => [db.name, db]));
  return discovered.map((name) => known.get(name) ?? { name, selected: false, alias: '' });
}
