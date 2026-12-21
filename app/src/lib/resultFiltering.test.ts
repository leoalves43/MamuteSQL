import { describe, expect, it } from 'vitest';
import { ResultFiltering } from './resultFiltering.svelte';
import type { QueryOutcome, ResultFilter } from './types';

class FakeRunner {
  received: ResultFilter[] = [];
  failure: string | null = null;
  run = async (filter: ResultFilter): Promise<QueryOutcome> => {
    this.received.push(filter);
    if (this.failure) throw this.failure;
    const set = { columns: ['id'], rows: [['1']], rows_affected: 1, truncated: false };
    return { sets: [set], elapsed_ms: 1 };
  };
}

describe('ResultFiltering', () => {
  it('runs nothing while the user keeps the unsaved changes', async () => {
    const runner = new FakeRunner();
    const filtering = new ResultFiltering(runner.run, async () => false);
    filtering.draft = 'id = 1';
    await filtering.submitCondition();
    expect([runner.received.length, filtering.draft]).toEqual([0, 'id = 1']);
  });

  it('runs the typed condition and returns to the full result when cleared', async () => {
    const runner = new FakeRunner();
    const filtering = new ResultFiltering(runner.run);
    filtering.draft = ' id = 1 ';
    await filtering.submitCondition();
    expect(runner.received).toEqual([{ condition: 'id = 1', columns: [] }]);
    expect(filtering.set?.rows).toEqual([['1']]);
    await filtering.clear();
    expect(filtering.set).toBeNull();
    expect(runner.received).toHaveLength(1);
  });

  it('keeps rows and text when the server refuses the condition', async () => {
    const runner = new FakeRunner();
    const filtering = new ResultFiltering(runner.run);
    filtering.draft = 'id = 1';
    await filtering.submitCondition();
    runner.failure = 'ERROR: syntax';
    filtering.draft = 'id = ';
    await filtering.submitCondition();
    expect(filtering.error).toBe('ERROR: syntax');
    expect(filtering.draft).toBe('id = ');
    expect(filtering.applied.condition).toBe('id = 1');
    expect(filtering.set).not.toBeNull();
    filtering.reset();
    expect([filtering.draft, filtering.error, filtering.set]).toEqual(['', '', null]);
  });
});
