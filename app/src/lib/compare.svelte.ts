// Spec 015: the state of the compare dialog: two schemas, their differences, what is ticked.
import type { DiffKind, Difference, SchemaRef } from './types';

export interface CompareBackend {
  schemaNames(database: string): Promise<string[]>;
  compare(source: SchemaRef, target: SchemaRef): Promise<Difference[]>;
  script(target: SchemaRef, chosen: Difference[]): Promise<string>;
}

/** The order the list shows: what others depend on first. */
export const KIND_ORDER: DiffKind[] = [
  'sequence',
  'routine',
  'table',
  'column',
  'constraint',
  'index',
  'view',
  'trigger',
];

export interface DifferenceGroup {
  kind: DiffKind;
  items: Difference[];
}

export const sameSchema = (a: SchemaRef, b: SchemaRef): boolean =>
  a.database === b.database && a.schema === b.schema;

export class CompareForm {
  source = $state<SchemaRef>({ database: '', schema: '' });
  target = $state<SchemaRef>({ database: '', schema: '' });
  schemas = $state<Record<string, string[]>>({});
  differences = $state<Difference[] | null>(null);
  ticked = $state<string[]>([]);
  busy = $state(false);
  error = $state('');

  constructor(
    private readonly backend: CompareBackend,
    readonly databases: string[],
    initial: SchemaRef,
  ) {
    this.source = { ...initial };
    this.target = { database: initial.database, schema: '' };
  }

  get canCompare(): boolean {
    const { source, target } = this;
    const chosen = !!source.schema && !!target.schema;
    return chosen && !sameSchema(source, target) && !this.busy;
  }

  get groups(): DifferenceGroup[] {
    const found = this.differences ?? [];
    return KIND_ORDER.map((kind) => ({
      kind,
      items: found.filter((difference) => difference.kind === kind),
    })).filter((group) => group.items.length > 0);
  }

  /** What the script will contain: the ticked differences, in listed order. */
  get chosen(): Difference[] {
    return (this.differences ?? []).filter((difference) => this.ticked.includes(difference.id));
  }

  async loadSchemas(database: string): Promise<void> {
    if (this.schemas[database]) return;
    try {
      this.schemas[database] = await this.backend.schemaNames(database);
    } catch (failure) {
      this.error = String(failure);
    }
  }

  async compare(): Promise<void> {
    if (!this.canCompare) return;
    this.busy = true;
    this.error = '';
    try {
      const found = await this.backend.compare(
        $state.snapshot(this.source),
        $state.snapshot(this.target),
      );
      this.differences = found;
      // A removal is never ticked for the owner: it has to be a choice.
      this.ticked = found.filter((difference) => !difference.destructive).map((d) => d.id);
    } catch (failure) {
      this.error = String(failure);
      this.differences = null;
    } finally {
      this.busy = false;
    }
  }

  toggle(id: string): void {
    this.ticked = this.ticked.includes(id)
      ? this.ticked.filter((ticked) => ticked !== id)
      : [...this.ticked, id];
  }

  /** Changing a schema invalidates the list shown for the old pair. */
  forget(): void {
    this.differences = null;
    this.ticked = [];
  }

  async script(): Promise<string | null> {
    if (this.chosen.length === 0) return null;
    try {
      return await this.backend.script($state.snapshot(this.target), $state.snapshot(this.chosen));
    } catch (failure) {
      this.error = String(failure);
      return null;
    }
  }
}
