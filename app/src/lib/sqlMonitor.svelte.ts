// Spec 019: the state of the SQL monitor window: the commands received, what is shown of them
// (filters never drop a command, they only hide it) and the pause.
import type { SqlEntry, SqlOrigin } from './types';

export const KEPT = 1000;

export interface MonitorBackend {
  /** Starts recording; every new command is handed to `onEntry`. */
  start(onEntry: (entry: SqlEntry) => void): Promise<void>;
  stop(): Promise<void>;
}

export interface MonitorFilter {
  text: string;
  connection: string;
  origin: SqlOrigin | '';
  onlyErrors: boolean;
}

export const noFilter: MonitorFilter = { text: '', connection: '', origin: '', onlyErrors: false };

export function matches(entry: SqlEntry, filter: MonitorFilter): boolean {
  const text = filter.text.trim().toLowerCase();
  if (text && !entry.sql.toLowerCase().includes(text)) return false;
  if (filter.connection && entry.connection !== filter.connection) return false;
  if (filter.origin && entry.origin !== filter.origin) return false;
  return !filter.onlyErrors || entry.error !== null;
}

/** The text to copy for commands: one block each, with when it ran and how long it took. */
export function asText(entries: SqlEntry[]): string {
  return entries
    .map((entry) => {
      const when = new Date(entry.at_ms).toISOString();
      const failure = entry.error ? `\n-- ERROR: ${entry.error}` : '';
      return `-- ${when} ${entry.connection} (${entry.duration_ms} ms)\n${entry.sql}${failure}`;
    })
    .join('\n\n');
}

export class SqlMonitorView {
  entries = $state.raw<SqlEntry[]>([]);
  filter = $state<MonitorFilter>({ ...noFilter });
  paused = $state(false);
  expanded = $state<number | null>(null);
  error = $state('');
  /** Commands that arrived while paused: shown on resume, never lost. */
  private held: SqlEntry[] = [];

  constructor(private readonly backend: MonitorBackend) {}

  get visible(): SqlEntry[] {
    return this.entries.filter((entry) => matches(entry, this.filter));
  }

  /** The connections seen so far, for the filter's choices. */
  get connections(): string[] {
    return [...new Set(this.entries.map((entry) => entry.connection))].sort();
  }

  async open(): Promise<void> {
    try {
      await this.backend.start((entry) => this.receive(entry));
    } catch (failure) {
      this.error = String(failure);
    }
  }

  async close(): Promise<void> {
    await this.backend.stop();
  }

  private receive(entry: SqlEntry): void {
    if (this.paused) {
      this.held.push(entry);
      return;
    }
    this.entries = [...this.entries, entry].slice(-KEPT);
  }

  togglePause(): void {
    this.paused = !this.paused;
    if (this.paused || this.held.length === 0) return;
    this.entries = [...this.entries, ...this.held].slice(-KEPT);
    this.held = [];
  }

  clear(): void {
    this.entries = [];
    this.held = [];
    this.expanded = null;
  }

  toggleExpanded(id: number): void {
    this.expanded = this.expanded === id ? null : id;
  }
}
