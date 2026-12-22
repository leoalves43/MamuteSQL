// Spec 017: the state of the copy-tables dialog: what to copy, where to, what the server
// would do, and how the run is going.
import type {
  CopiedTable,
  CopyOptions,
  CopyPreview,
  CopyProgress,
  CopyRequest,
  SchemaRef,
} from './types';

export interface CopyBackend {
  schemaNames(database: string): Promise<string[]>;
  tableNames(database: string, schema: string): Promise<string[]>;
  preview(request: CopyRequest): Promise<CopyPreview>;
  run(
    copyId: string,
    request: CopyRequest,
    confirm: string | null,
    onProgress: (step: CopyProgress) => void,
  ): Promise<CopiedTable[]>;
  cancel(copyId: string): Promise<void>;
}

export type CopyStage = 'choose' | 'running' | 'done';

export interface CopyContext {
  serverId: string;
  databases: string[];
  source: SchemaRef;
  readOnly: boolean;
  production: boolean;
}

export const sameSchemaRef = (a: SchemaRef, b: SchemaRef): boolean =>
  a.database === b.database && a.schema === b.schema;

export class CopyForm {
  target = $state<SchemaRef>({ database: '', schema: '' });
  schemas = $state<Record<string, string[]>>({});
  tables = $state<string[]>([]);
  filter = $state('');
  ticked = $state<string[]>([]);
  names = $state<Record<string, string>>({});
  options = $state<CopyOptions>({
    include_data: true,
    include_keys: true,
    include_foreign_keys: true,
  });
  preview = $state<CopyPreview | null>(null);
  stage = $state<CopyStage>('choose');
  progress = $state<CopyProgress | null>(null);
  copied = $state<CopiedTable[]>([]);
  seconds = $state(0);
  confirmText = $state('');
  busy = $state(false);
  error = $state('');
  private copyId = '';

  constructor(
    private readonly backend: CopyBackend,
    readonly context: CopyContext,
    private readonly now: () => number = Date.now,
  ) {
    this.target = { database: context.source.database, schema: '' };
  }

  /** The tables the find box leaves, in listed order. */
  get visible(): string[] {
    const text = this.filter.trim().toLowerCase();
    return this.tables.filter((name) => name.toLowerCase().includes(text));
  }

  targetName(table: string): string {
    return this.names[table] ?? table;
  }

  get canReview(): boolean {
    const { source } = this.context;
    const where = this.target.schema !== '' && !sameSchemaRef(source, this.target);
    return where && this.ticked.length > 0 && !this.busy && !this.context.readOnly;
  }

  /** Production asks for the target schema's name typed, so a slip cannot copy there. */
  get confirmed(): boolean {
    return !this.context.production || this.confirmText === this.target.schema;
  }

  get rowsToCopy(): number {
    const tables = this.preview?.tables ?? [];
    return tables.filter((table) => !table.conflict).reduce((sum, table) => sum + table.rows, 0);
  }

  get canRun(): boolean {
    const tables = this.preview?.tables ?? [];
    const something = tables.some((table) => !table.conflict);
    return something && this.confirmed && !this.busy && !this.context.readOnly;
  }

  async loadSchemas(database: string): Promise<void> {
    if (this.schemas[database]) return;
    try {
      this.schemas[database] = await this.backend.schemaNames(database);
    } catch (failure) {
      this.error = String(failure);
    }
  }

  async loadTables(): Promise<void> {
    const { database, schema } = this.context.source;
    try {
      this.tables = await this.backend.tableNames(database, schema);
    } catch (failure) {
      this.error = String(failure);
    }
  }

  toggle(table: string): void {
    this.ticked = this.ticked.includes(table)
      ? this.ticked.filter((name) => name !== table)
      : [...this.ticked, table];
    this.forget();
  }

  /** Ticks every table the find box shows, or unticks them when all are ticked already. */
  toggleVisible(): void {
    const shown = this.visible;
    const all = shown.every((name) => this.ticked.includes(name));
    const rest = this.ticked.filter((name) => !shown.includes(name));
    this.ticked = all ? rest : [...rest, ...shown.filter((name) => !rest.includes(name))];
    this.forget();
  }

  rename(table: string, name: string): void {
    this.names[table] = name;
    this.forget();
  }

  /** Any change of choice invalidates the preview shown for the old ones. */
  forget(): void {
    this.preview = null;
  }

  request(): CopyRequest {
    return {
      server_id: this.context.serverId,
      source: $state.snapshot(this.context.source),
      target: $state.snapshot(this.target),
      choices: this.tables
        .filter((table) => this.ticked.includes(table))
        .map((source) => ({ source, target: this.targetName(source).trim() })),
      options: $state.snapshot(this.options),
    };
  }

  async review(): Promise<void> {
    if (!this.canReview) return;
    this.busy = true;
    this.error = '';
    try {
      this.preview = await this.backend.preview(this.request());
    } catch (failure) {
      this.error = String(failure);
      this.preview = null;
    } finally {
      this.busy = false;
    }
  }

  async run(): Promise<void> {
    if (!this.canRun) return;
    this.stage = 'running';
    this.busy = true;
    this.error = '';
    this.progress = null;
    this.copyId = `copy-${this.now()}`;
    const started = this.now();
    try {
      const confirm = this.context.production ? this.confirmText : null;
      const report = (step: CopyProgress) => (this.progress = step);
      this.copied = await this.backend.run(this.copyId, this.request(), confirm, report);
      this.seconds = Math.max(0, Math.round((this.now() - started) / 1000));
      this.stage = 'done';
    } catch (failure) {
      this.error = String(failure);
      this.stage = 'choose';
    } finally {
      this.busy = false;
    }
  }

  async cancel(): Promise<void> {
    if (this.stage !== 'running') return;
    await this.backend.cancel(this.copyId);
  }
}
