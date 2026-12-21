export interface UpdateInfo {
  version: string;
  notes: string;
  /** False for packages the system installed: the app can only point to the release. */
  canInstall: boolean;
  url: string;
}

export interface UpdateBackend {
  /** The release newer than the running app, or null when it is current. */
  check(): Promise<UpdateInfo | null>;
  /** Downloads, verifies and installs, then reopens the app. `fraction` is null if unknown. */
  install(onProgress: (fraction: number | null) => void): Promise<void>;
}

export interface UpdateContext {
  storage: Pick<Storage, 'getItem' | 'setItem'>;
  now(): number;
  currentVersion: string;
  /** Installing closes the app: false keeps it open (unsaved changes). */
  mayClose(): Promise<boolean>;
}

export type UpdateStatus = 'idle' | 'checking' | 'current' | 'available' | 'installing' | 'failed';

const AUTO_KEY = 'mamutesql.update.auto';
const LAST_KEY = 'mamutesql.update.last';
const DAY_MS = 24 * 60 * 60 * 1000;

interface LastCheck {
  at: number;
  found: UpdateInfo | null;
}

/**
 * Whether there is a newer version, and installing it (spec 008).
 *
 * `await update.checkOnStart(); if (update.status === 'available') showNotice();`
 */
export class AppUpdate {
  status = $state<UpdateStatus>('idle');
  info = $state.raw<UpdateInfo | null>(null);
  progress = $state<number | null>(null);
  error = $state('');
  auto = $state(true);

  constructor(
    private readonly backend: UpdateBackend,
    private readonly context: UpdateContext,
  ) {
    this.auto = context.storage.getItem(AUTO_KEY) !== 'off';
  }

  setAuto(on: boolean): void {
    this.auto = on;
    this.context.storage.setItem(AUTO_KEY, on ? 'on' : 'off');
  }

  /** At most one request a day, and silent when it fails: being offline is not an error here. */
  async checkOnStart(): Promise<void> {
    if (!this.auto) return;
    const last = this.lastCheck();
    if (last && this.context.now() - last.at < DAY_MS) return this.remember(last.found);
    try {
      this.show(await this.request());
    } catch {
      this.status = 'idle';
    }
  }

  /** Asked from the menu: always requests, and says what went wrong. */
  async checkNow(): Promise<void> {
    if (this.status === 'checking' || this.status === 'installing') return;
    this.status = 'checking';
    this.error = '';
    try {
      this.show(await this.request());
    } catch (failure) {
      this.fail(failure);
    }
  }

  async install(): Promise<void> {
    if (this.status === 'installing' || !this.info?.canInstall) return;
    if (!(await this.context.mayClose())) return;
    this.status = 'installing';
    this.progress = null;
    this.error = '';
    try {
      await this.backend.install((fraction) => (this.progress = fraction));
    } catch (failure) {
      this.fail(failure);
    }
  }

  private async request(): Promise<UpdateInfo | null> {
    const found = await this.backend.check();
    const last: LastCheck = { at: this.context.now(), found };
    this.context.storage.setItem(LAST_KEY, JSON.stringify(last));
    return found;
  }

  private show(found: UpdateInfo | null): void {
    this.info = found;
    this.status = found ? 'available' : 'current';
  }

  /** The answer of an earlier check today, unless that version has been installed since. */
  private remember(found: UpdateInfo | null): void {
    if (found && found.version !== this.context.currentVersion) this.show(found);
  }

  private lastCheck(): LastCheck | null {
    try {
      return JSON.parse(this.context.storage.getItem(LAST_KEY) ?? 'null') as LastCheck | null;
    } catch {
      return null;
    }
  }

  private fail(failure: unknown): void {
    this.error = String(failure);
    this.status = 'failed';
  }
}
