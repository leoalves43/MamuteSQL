import { emptyFilter, isEmptyFilter } from './resultFilter';
import type { QueryOutcome, ResultFilter, ResultSet } from './types';

/**
 * The filter state of one query tab. `run` executes the last statement again with the filter.
 *
 * `const filtering = new ResultFiltering((filter) => runLast(filter));`
 */
export class ResultFiltering {
  /** What is typed in the condition box, applied or not. */
  draft = $state('');
  applied = $state.raw<ResultFilter>(emptyFilter());
  /** The filtered rows; null shows the unfiltered result. */
  set = $state.raw<ResultSet | null>(null);
  error = $state('');
  busy = $state(false);
  constructor(
    private readonly run: (filter: ResultFilter) => Promise<QueryOutcome>,
    /** Asked first: other rows would drop unsaved changes. False keeps what is on screen. */
    private readonly release: () => Promise<boolean> = async () => true,
  ) {}

  /** A new run of the editor text starts unfiltered. */
  reset(): void {
    this.draft = '';
    this.applied = emptyFilter();
    this.set = null;
    this.error = '';
  }

  /** On failure the previous rows and the typed text stay. */
  async apply(filter: ResultFilter): Promise<void> {
    if (this.busy || !(await this.release()) || this.busy) return;
    this.busy = true;
    try {
      this.set = isEmptyFilter(filter) ? null : ((await this.run(filter)).sets[0] ?? null);
      this.applied = filter;
      this.error = '';
    } catch (failure) {
      this.error = String(failure);
    } finally {
      this.busy = false;
    }
  }

  submitCondition(): Promise<void> {
    return this.apply({ ...this.applied, condition: this.draft.trim() });
  }

  clear(): Promise<void> {
    this.draft = '';
    return this.apply(emptyFilter());
  }
}
