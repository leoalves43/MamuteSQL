// Spec 021: the calls of the server configuration window.
import { invoke } from '@tauri-apps/api/core';

export interface ServerSetting {
  name: string;
  value: string;
  unit: string;
  category: string;
  description: string;
  /** `postmaster` needs a restart; `internal` cannot be changed. */
  context: string;
  kind: string;
  choices: string[];
  pending_restart: boolean;
  source: string;
}

export interface HbaFile {
  path: string;
  content: string;
  editable: boolean;
}

export interface ServerConfigApi {
  settings(serverId: string, database: string): Promise<ServerSetting[]>;
  settingScript(name: string, value: string | null): Promise<string>;
  applySetting(
    serverId: string,
    database: string,
    name: string,
    value: string | null,
  ): Promise<void>;
  hbaFile(serverId: string, database: string): Promise<HbaFile>;
  /** Resolves to the path of the backup left on the server. */
  saveHba(serverId: string, database: string, original: string, updated: string): Promise<string>;
}

export const tauriServerConfig: ServerConfigApi = {
  settings: (serverId, database) => invoke('server_settings', { serverId, database }),
  settingScript: (name, value) => invoke('setting_script', { name, value }),
  applySetting: (serverId, database, name, value) =>
    invoke('apply_setting', { serverId, database, name, value }),
  hbaFile: (serverId, database) => invoke('hba_file', { serverId, database }),
  saveHba: (serverId, database, original, updated) =>
    invoke('save_hba', { serverId, database, original, updated }),
};
