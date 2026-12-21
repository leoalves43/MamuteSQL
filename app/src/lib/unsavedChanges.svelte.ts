/** Something on screen that holds changes not yet saved: the `CellEdits` of a tab. */
export interface Discardable {
  readonly count: number;
  discard(): void;
}

/**
 * Which tabs hold unsaved changes, and the one question asked before they are lost.
 *
 * `if (await unsaved.confirm([tabId])) closeTheTab();`
 */
export class UnsavedChanges {
  private readonly sources = new Map<string, Discardable>();
  /** Set while the user is being asked. */
  question = $state.raw<{ count: number; answer: (discard: boolean) => void } | null>(null);

  /** Returns how to forget the tab again. */
  register(tabId: string, source: Discardable): () => void {
    this.sources.set(tabId, source);
    return () => void this.sources.delete(tabId);
  }

  /** True when there is nothing to lose, or the user accepts losing it (it is then discarded). */
  confirm(tabIds: string[] = [...this.sources.keys()]): Promise<boolean> {
    const dirty = tabIds
      .map((id) => this.sources.get(id))
      .filter((source) => source !== undefined && source.count > 0) as Discardable[];
    if (dirty.length === 0) return Promise.resolve(true);
    // A second request while asking is refused: the first one still needs its answer.
    if (this.question) return Promise.resolve(false);
    const count = dirty.reduce((total, source) => total + source.count, 0);
    return new Promise((resolve) => {
      const answer = (discard: boolean) => {
        this.question = null;
        if (discard) dirty.forEach((source) => source.discard());
        resolve(discard);
      };
      this.question = { count, answer };
    });
  }
}
