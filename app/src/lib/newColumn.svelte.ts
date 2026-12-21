// Spec 013, AC96 and AC97: the new-column dialog's fields, preview and run.
import type { ColumnDef, Script } from './types';

export interface ColumnBackend {
  script(column: ColumnDef): Promise<Script>;
  add(column: ColumnDef): Promise<void>;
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

export class NewColumnForm {
  name = $state('');
  typeName = $state('');
  defaultValue = $state('');
  nullable = $state(true);
  typed = $state('');
  script = $state<Script | null>(null);
  error = $state('');
  busy = $state(false);

  constructor(
    private readonly backend: ColumnBackend,
    readonly table: string,
    private readonly production: boolean,
  ) {}

  column(): ColumnDef {
    return {
      name: this.name.trim(),
      type_name: this.typeName.trim(),
      not_null: !this.nullable,
      default: this.defaultValue.trim() || null,
      identity: null,
      generated: null,
    };
  }

  get needsTypedName(): boolean {
    return this.production;
  }

  get canRun(): boolean {
    const confirmed = !this.production || this.typed === this.table;
    return !this.busy && this.script !== null && confirmed;
  }

  /** The preview for what is typed now; a blank name or type shows none. */
  async refresh() {
    const column = this.column();
    this.script = null;
    this.error = '';
    if (!column.name || !column.type_name) return;
    const isCurrent = () => JSON.stringify(column) === JSON.stringify(this.column());
    try {
      const script = await this.backend.script(column);
      // An answer for older typing is dropped.
      if (isCurrent()) this.script = script;
    } catch (failure) {
      if (isCurrent()) this.error = String(failure);
    }
  }

  async run(): Promise<boolean> {
    if (!this.canRun) return false;
    this.busy = true;
    this.error = '';
    try {
      await this.backend.add(this.column());
      return true;
    } catch (failure) {
      this.error = String(failure);
      return false;
    } finally {
      this.busy = false;
    }
  }
}
