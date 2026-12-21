// State of the dialog that creates, edits, toggles or drops one trigger (spec 012).
import { t } from './i18n/index.svelte';
import type { TriggerChange, TriggerInfo } from './types';

export type TriggerAction = TriggerChange['action'];

export interface TriggerBackend {
  script(change: TriggerChange): Promise<string>;
  apply(change: TriggerChange): Promise<void>;
}

const quoted = (name: string) => `"${name.replace(/"/g, '""')}"`;

/** Starting point of a new trigger: `newTriggerSql('geo', 'orders')`. */
export function newTriggerSql(schema: string, table: string): string {
  return [
    `-- ${t('tg.templateHint')}`,
    'CREATE TRIGGER trigger_name',
    `    BEFORE INSERT OR UPDATE ON ${quoted(schema)}.${quoted(table)}`,
    '    FOR EACH ROW',
    '    EXECUTE PROCEDURE schema_name.function_name();',
  ].join('\n');
}

export class TriggerForm {
  sql = $state('');
  /** The trigger name retyped, asked before dropping on production. */
  typed = $state('');
  script = $state('');
  error = $state('');
  busy = $state(false);
  #latest = 0;

  constructor(
    private readonly backend: TriggerBackend,
    readonly action: TriggerAction,
    readonly name: string,
    initialSql: string,
    private readonly production: boolean,
  ) {
    this.sql = initialSql;
  }

  static forTrigger(
    backend: TriggerBackend,
    action: Exclude<TriggerAction, 'create'>,
    trigger: TriggerInfo,
    production: boolean,
  ): TriggerForm {
    const sql = action === 'replace' ? `${trigger.definition};` : '';
    return new TriggerForm(backend, action, trigger.name, sql, production);
  }

  get editsSql(): boolean {
    return this.action === 'create' || this.action === 'replace';
  }

  get needsTypedName(): boolean {
    return this.action === 'drop' && this.production;
  }

  get canRun(): boolean {
    if (this.busy || !this.script) return false;
    return !this.needsTypedName || this.typed === this.name;
  }

  change(): TriggerChange {
    if (this.action === 'create') return { action: 'create', sql: this.sql };
    if (this.action === 'replace') return { action: 'replace', name: this.name, sql: this.sql };
    return { action: this.action, name: this.name };
  }

  /** Rebuilds the preview. A slower, older answer never replaces a newer one. */
  async refresh(): Promise<void> {
    const turn = ++this.#latest;
    this.script = '';
    this.error = '';
    try {
      const script = await this.backend.script(this.change());
      if (turn === this.#latest) this.script = script;
    } catch (failure) {
      if (turn === this.#latest) this.error = String(failure);
    }
  }

  /** True when the change was made. */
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
