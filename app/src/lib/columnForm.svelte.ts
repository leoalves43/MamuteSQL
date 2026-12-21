// Specs 013 and 014: fields, preview and run of the column dialogs.
import type { ColumnChange, ColumnDef, ColumnDependent, Script } from './types';

export interface ColumnBackend {
  script(change: ColumnChange): Promise<Script>;
  apply(change: ColumnChange): Promise<void>;
  dependents(column: string): Promise<ColumnDependent[]>;
}

export const COMMON_TYPES = [
  'integer',
  'bigint',
  'numeric(12,2)',
  'text',
  'varchar(100)',
  'char(1)',
  'boolean',
  'date',
  'timestamp',
  'timestamptz',
  'uuid',
  'jsonb',
  'bytea',
];

/** What both dialogs share: the typed confirmation and one run at a time. */
abstract class ConfirmedRun {
  typed = $state('');
  script = $state<Script | null>(null);
  error = $state('');
  busy = $state(false);

  constructor(
    protected readonly backend: ColumnBackend,
    /** The name to type before running; null asks for nothing. */
    readonly confirmWith: string | null,
  ) {}

  protected abstract change(): ColumnChange;

  get canRun(): boolean {
    const confirmed = this.confirmWith === null || this.typed === this.confirmWith;
    return !this.busy && !!this.script?.sql && confirmed;
  }

  async run(): Promise<boolean> {
    if (!this.canRun) return false;
    this.busy = true;
    this.error = '';
    try {
      await this.backend.apply(this.change());
      return true;
    } catch (failure) {
      this.error = String(failure);
      return false;
    } finally {
      this.busy = false;
    }
  }
}

/** A new column, or the change of `current`. */
export class ColumnForm extends ConfirmedRun {
  name = $state('');
  typeName = $state('');
  defaultValue = $state('');
  nullable = $state(true);

  constructor(
    backend: ColumnBackend,
    table: string,
    production: boolean,
    readonly current: ColumnDef | null = null,
  ) {
    super(backend, production ? (current?.name ?? table) : null);
    if (!current) return;
    this.name = current.name;
    this.typeName = current.type_name;
    this.defaultValue = current.default ?? '';
    this.nullable = !current.not_null;
  }

  column(): ColumnDef {
    return {
      // An untouched name is kept as it is, even with spaces around it.
      name: this.name === this.current?.name ? this.name : this.name.trim(),
      type_name: this.typeName.trim(),
      not_null: !this.nullable,
      default: this.defaultValue.trim() || null,
      identity: this.current?.identity ?? null,
      generated: this.current?.generated ?? null,
    };
  }

  change(): ColumnChange {
    const column = this.column();
    return this.current
      ? { action: 'change', original: this.current.name, column }
      : { action: 'add', column };
  }

  /** The preview for what is typed now; a blank name or type shows none. */
  async refresh() {
    const change = this.change();
    this.script = null;
    this.error = '';
    const { name, type_name } = this.column();
    if (!name || !type_name) return;
    const isCurrent = () => JSON.stringify(change) === JSON.stringify(this.change());
    try {
      const script = await this.backend.script(change);
      // An answer for older typing is dropped.
      if (isCurrent()) this.script = script;
    } catch (failure) {
      if (isCurrent()) this.error = String(failure);
    }
  }
}

/** The drop of one column: always confirmed by typing its name. */
export class DropColumnForm extends ConfirmedRun {
  dependents = $state<ColumnDependent[] | null>(null);

  constructor(
    backend: ColumnBackend,
    readonly column: string,
  ) {
    super(backend, column);
  }

  change(): ColumnChange {
    return { action: 'drop', original: this.column };
  }

  async load() {
    try {
      this.dependents = await this.backend.dependents(this.column);
      this.script = await this.backend.script(this.change());
    } catch (failure) {
      this.error = String(failure);
    }
  }
}
