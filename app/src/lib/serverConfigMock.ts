// The server configuration of the browser demo (`/?demo`).
import type { HbaFile, ServerConfigApi, ServerSetting } from './serverConfigApi';

const setting = (name: string, value: string, context: string, description: string) => ({
  name,
  value,
  unit: '',
  category: 'Demo',
  description,
  context,
  kind: value === 'on' || value === 'off' ? 'bool' : 'string',
  choices: [],
  pending_restart: false,
  source: 'configuration file',
});

export function demoServerConfig(): ServerConfigApi {
  const settings: ServerSetting[] = [
    setting('log_statement', 'none', 'superuser', 'Sets the type of statements logged.'),
    setting('max_connections', '100', 'postmaster', 'Sets the maximum number of connections.'),
    setting('work_mem', '4MB', 'user', 'Sets the memory used by sorts and hashes.'),
  ];
  const hba: HbaFile = {
    path: '/var/lib/postgresql/data/pg_hba.conf',
    content: '# TYPE DATABASE USER ADDRESS METHOD\nhost all all 0.0.0.0/0 scram-sha-256\n',
    editable: true,
  };
  return {
    async settings() {
      return structuredClone(settings);
    },
    async settingScript(name, value) {
      const change = value === null ? `RESET ${name}` : `SET ${name} = '${value}'`;
      return `ALTER SYSTEM ${change};\nSELECT pg_reload_conf();\n`;
    },
    async applySetting(_serverId, _database, name, value) {
      const found = settings.find((entry) => entry.name === name);
      if (!found) throw new Error(`setting ${name} does not exist (mock)`);
      if (found.context === 'postmaster') found.pending_restart = true;
      else found.value = value ?? '';
    },
    async hbaFile() {
      return { ...hba };
    },
    async saveHba(_serverId, _database, _original, updated) {
      if (/nonsense/.test(updated)) throw 'the server rejects the file (mock)';
      hba.content = updated;
      return `${hba.path}.mamutesql.bak`;
    },
  };
}
