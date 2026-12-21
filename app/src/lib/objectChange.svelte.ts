// State of the duplicate / rename / drop dialog (spec 009).
import { validateNewName } from './objects';
import type { CatalogObject, ObjectChange, ObjectRequest, Script } from './types';

export type ChangeAction = ObjectChange['action'];

export interface ObjectChangeBackend {
  signatures(object: CatalogObject): Promise<string[]>;
  script(request: ObjectRequest): Promise<Script>;
  /** Objects a drop would take along, or null. */
  dependents(request: ObjectRequest): Promise<string | null>;
  apply(request: ObjectRequest): Promise<void>;
}

const isRoutine = (object: CatalogObject) =>
  object.kind === 'function' || object.kind === 'procedure';

export class ObjectChangeForm {
  targetSchema = $state('');
  newName = $state('');
  includeData = $state(false);
  includeForeignKeys = $state(true);
  includeTriggers = $state(true);
  cascade = $state(false);
  /** `null` means every signature of the routine. */
  signature = $state<string | null>(null);
  /** The object name retyped, asked before dropping on production. */
  typed = $state('');
  signatures = $state<string[]>([]);
  script = $state<Script | null>(null);
  dependents = $state<string | null>(null);
  error = $state('');
  busy = $state(false);
  #latest = 0;

  constructor(
    private readonly backend: ObjectChangeBackend,
    readonly object: CatalogObject,
    readonly action: ChangeAction,
    private readonly production: boolean,
  ) {
    this.targetSchema = object.schema;
    this.newName = action === 'duplicate' ? `${object.name}_copy` : object.name;
  }

  get nameProblem(): string {
    if (this.action === 'drop') return '';
    const schema = this.action === 'duplicate' ? this.targetSchema : this.object.schema;
    return validateNewName(this.object, schema, this.newName);
  }

  get needsTypedName(): boolean {
    return this.action === 'drop' && this.production;
  }

  get canRun(): boolean {
    if (this.busy || !this.script) return false;
    if (this.needsTypedName && this.typed !== this.object.name) return false;
    return this.dependents === null || this.cascade;
  }

  request(): ObjectRequest {
    const { schema, name, kind } = this.object;
    return { schema, name, kind, change: this.change() };
  }

  private change(): ObjectChange {
    if (this.action === 'drop') {
      return { action: 'drop', cascade: this.cascade, signature: this.signature };
    }
    if (this.action === 'rename') {
      return { action: 'rename', new_name: this.newName, signature: this.signature };
    }
    return {
      action: 'duplicate',
      target_schema: this.targetSchema,
      new_name: this.newName,
      include_data: this.includeData,
      include_foreign_keys: this.includeForeignKeys,
      include_triggers: this.includeTriggers,
    };
  }

  async loadSignatures(): Promise<void> {
    if (!isRoutine(this.object) || this.action === 'duplicate') return;
    try {
      this.signatures = await this.backend.signatures(this.object);
    } catch (failure) {
      this.error = String(failure);
    }
  }

  /** Rebuilds the preview. A slower, older answer never replaces a newer one. */
  async refresh(): Promise<void> {
    const turn = ++this.#latest;
    this.script = null;
    this.error = '';
    if (this.nameProblem) return;
    const request = this.request();
    try {
      const dropping = this.action === 'drop';
      const dependents = dropping ? await this.backend.dependents(request) : null;
      const script = await this.backend.script(request);
      if (turn !== this.#latest) return;
      this.dependents = dependents;
      this.script = script;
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
      await this.backend.apply(this.request());
      return true;
    } catch (failure) {
      this.error = String(failure);
      return false;
    } finally {
      this.busy = false;
    }
  }
}
