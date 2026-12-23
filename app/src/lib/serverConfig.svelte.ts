// Spec 021: the state of the server configuration window.
import type { HbaFile, ServerConfigApi, ServerSetting } from './serverConfigApi';

export interface ServerTarget {
  serverId: string;
  database: string;
}

/** A change shown to the owner and not yet run. `value: null` resets the setting. */
export interface PendingSetting {
  name: string;
  value: string | null;
  script: string;
}

export class ServerConfig {
  settings = $state<ServerSetting[]>([]);
  filter = $state('');
  chosen = $state<ServerSetting | null>(null);
  draft = $state('');
  pending = $state<PendingSetting | null>(null);
  hba = $state<HbaFile | null>(null);
  hbaText = $state('');
  /** Set after a save: where the previous file went. */
  backup = $state('');
  error = $state('');
  busy = $state(false);

  constructor(
    private readonly api: ServerConfigApi,
    private readonly target: ServerTarget,
  ) {}

  get shown(): ServerSetting[] {
    const wanted = this.filter.trim().toLowerCase();
    return this.settings.filter((setting) =>
      `${setting.name} ${setting.category} ${setting.description}`.toLowerCase().includes(wanted),
    );
  }

  get hbaChanged(): boolean {
    return this.hba !== null && this.hbaText !== this.hba.content;
  }

  get restartPending(): string[] {
    return this.settings.filter((s) => s.pending_restart).map((s) => s.name);
  }

  private async attempt(work: () => Promise<void>): Promise<void> {
    this.busy = true;
    this.error = '';
    try {
      await work();
    } catch (failure) {
      this.error = String(failure);
    } finally {
      this.busy = false;
    }
  }

  private async readSettings(): Promise<void> {
    const { serverId, database } = this.target;
    this.settings = await this.api.settings(serverId, database);
    const name = this.chosen?.name;
    if (name) this.chosen = this.settings.find((s) => s.name === name) ?? null;
  }

  loadSettings = () => this.attempt(() => this.readSettings());

  choose(setting: ServerSetting): void {
    this.chosen = setting;
    this.draft = setting.value;
    this.pending = null;
  }

  prepare = (value: string | null) =>
    this.attempt(async () => {
      const name = this.chosen?.name;
      if (!name) return;
      this.pending = { name, value, script: await this.api.settingScript(name, value) };
    });

  apply = () =>
    this.attempt(async () => {
      const change = this.pending;
      if (!change) return;
      this.pending = null;
      const { serverId, database } = this.target;
      await this.api.applySetting(serverId, database, change.name, change.value);
      await this.readSettings();
      this.draft = this.chosen?.value ?? '';
    });

  private async readHba(): Promise<void> {
    this.hba = await this.api.hbaFile(this.target.serverId, this.target.database);
    this.hbaText = this.hba.content;
  }

  loadHba = () => this.attempt(() => this.readHba());

  /** On failure the typed text stays, so it can be fixed and saved again. */
  saveHba = () =>
    this.attempt(async () => {
      if (!this.hba) return;
      this.backup = '';
      const { serverId, database } = this.target;
      this.backup = await this.api.saveHba(serverId, database, this.hba.content, this.hbaText);
      await this.readHba();
    });
}
