// Spec 010: what the backup and restore dialogs show and decide.
import type { DumpRequest, JobTarget, RestoreRequest, TransferBackend } from './backupApi';

const KEPT_LINES = 200;
export const TOOLS_FOLDER_KEY = 'mamutesql.pgToolsFolder';

export interface JobServer {
  serverId: string;
  database: string;
  production: boolean;
}

type Ids = () => string;
const randomId: Ids = () => crypto.randomUUID();

/** One run: its output, how it ended, and cancelling it. */
export class TransferRun {
  running = $state(false);
  cancelled = $state(false);
  done = $state(false);
  error = $state('');
  lines = $state<string[]>([]);
  toolsFolder = $state<string | null>(null);
  private jobId = '';

  constructor(
    readonly backend: TransferBackend,
    private readonly store: Storage,
    private readonly newId: Ids = randomId,
  ) {
    this.toolsFolder = store.getItem(TOOLS_FOLDER_KEY);
  }

  useFolder(folder: string | null) {
    this.toolsFolder = folder;
    if (folder) this.store.setItem(TOOLS_FOLDER_KEY, folder);
    else this.store.removeItem(TOOLS_FOLDER_KEY);
  }

  private line = (text: string) => {
    this.lines = [...this.lines.slice(1 - KEPT_LINES), text];
  };

  async start<T>(
    server: JobServer,
    job: (target: JobTarget, onLine: (line: string) => void) => Promise<T>,
  ): Promise<T | null> {
    this.jobId = this.newId();
    Object.assign(this, { running: true, cancelled: false, done: false, error: '', lines: [] });
    try {
      const result = await job(this.target(server), this.line);
      this.done = true;
      return result;
    } catch (failure) {
      if (!this.cancelled) this.error = String(failure);
      return null;
    } finally {
      this.running = false;
    }
  }

  private target(server: JobServer): JobTarget {
    return {
      job_id: this.jobId,
      server_id: server.serverId,
      database: server.database,
      tools_folder: this.toolsFolder,
    };
  }

  async cancel() {
    if (!this.running) return;
    this.cancelled = true;
    await this.backend.cancel(this.jobId);
  }
}

export class BackupForm {
  format = $state<DumpRequest['format']>('custom');
  content = $state<DumpRequest['content']>('everything');
  /** Empty means the whole database. */
  schemas = $state<string[]>([]);
  file = $state('');

  constructor(
    readonly server: JobServer,
    readonly run: TransferRun,
    schema: string | null = null,
  ) {
    this.schemas = schema ? [schema] : [];
  }

  get extension(): string {
    return this.format === 'custom' ? 'dump' : 'sql';
  }

  get defaultName(): string {
    const part = this.schemas.length === 1 ? `-${this.schemas[0]}` : '';
    return `${this.server.database}${part}.${this.extension}`;
  }

  /** The file must be picked again: its extension belongs to the format. */
  setFormat(format: DumpRequest['format']) {
    this.format = format;
    this.file = '';
  }

  toggleSchema(schema: string) {
    this.schemas = this.schemas.includes(schema)
      ? this.schemas.filter((name) => name !== schema)
      : [...this.schemas, schema];
  }

  get canRun(): boolean {
    return !this.run.running && this.file !== '';
  }

  async start() {
    const { file, format, content, schemas } = this;
    const request = { file, format, content, schemas: [...schemas] };
    await this.run.start(this.server, (target, onLine) =>
      this.run.backend.backup(target, request, onLine),
    );
  }
}

export class RestoreForm {
  file = $state('');
  intoNew = $state(true);
  newName = $state('');
  allOrNothing = $state(true);
  clean = $state(false);
  typed = $state('');
  errors = $state(0);

  constructor(
    readonly server: JobServer,
    readonly run: TransferRun,
  ) {}

  get targetDatabase(): string {
    return this.intoNew ? this.newName.trim() : this.server.database;
  }

  /** AC81: only a .dump into a database that already has objects. */
  get canClean(): boolean {
    return !this.intoNew && this.file !== '' && !this.file.toLowerCase().endsWith('.sql');
  }

  /** AC80: an existing database or production asks for the name. */
  get needsTypedName(): boolean {
    return !this.intoNew || this.server.production;
  }

  get canRun(): boolean {
    const name = this.targetDatabase;
    const confirmed = !this.needsTypedName || this.typed === name;
    return !this.run.running && this.file !== '' && name !== '' && confirmed;
  }

  private request(): RestoreRequest {
    const options = { clean: this.canClean && this.clean, all_or_nothing: this.allOrNothing };
    return { file: this.file, options, create_database: this.intoNew };
  }

  /** The database restored into, or null when it did not finish. */
  async start(): Promise<string | null> {
    if (!this.canRun) return null;
    const database = this.targetDatabase;
    const report = await this.run.start({ ...this.server, database }, (target, onLine) =>
      this.run.backend.restore(target, this.request(), onLine),
    );
    this.errors = report?.errors ?? 0;
    return report ? database : null;
  }
}
