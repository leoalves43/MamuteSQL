import { describe, expect, it } from 'vitest';
import { describeStep, initialSteps, runScript } from './scriptRun';
import type { QueryOutcome, StatementSpan } from './types';

const spans: StatementSpan[] = ['select 1', 'bad', 'select 3'].map((text, i) => ({
  from: i * 10,
  to: i * 10 + text.length,
  text,
}));

/** Named fake: succeeds except for the statement "bad"; records what it ran. */
class FakeRunner {
  ran: string[] = [];
  run = async (text: string): Promise<QueryOutcome> => {
    this.ran.push(text);
    if (text === 'bad') throw new Error('syntax error at "bad"');
    const set = { columns: ['n'], rows: [['1']], rows_affected: 0, truncated: false };
    return { sets: [set], elapsed_ms: 4 };
  };
}

const options = (stopOnError: boolean, cancelled = () => false) => ({
  stopOnError,
  onUpdate: () => {},
  isCancelled: cancelled,
});

describe('runScript', () => {
  it('stops at the first error and marks the rest skipped', async () => {
    const fake = new FakeRunner();
    const steps = await runScript(initialSteps(spans), fake.run, options(true));
    expect(steps.map((s) => s.status)).toEqual(['ok', 'error', 'skipped']);
    expect(fake.ran).toEqual(['select 1', 'bad']);
    expect(steps[1]?.error).toContain('syntax error');
  });
  it('keeps going after an error when asked to', async () => {
    const fake = new FakeRunner();
    const steps = await runScript(initialSteps(spans), fake.run, options(false));
    expect(steps.map((s) => s.status)).toEqual(['ok', 'error', 'ok']);
  });
  it('skips what is left once cancelled', async () => {
    const fake = new FakeRunner();
    let calls = 0;
    const steps = await runScript(
      initialSteps(spans),
      fake.run,
      options(false, () => calls++ >= 1),
    );
    expect(steps.map((s) => s.status)).toEqual(['ok', 'skipped', 'skipped']);
  });
});

describe('describeStep', () => {
  it('summarises rows and timing, or shows the error', async () => {
    const steps = await runScript(initialSteps(spans), new FakeRunner().run, options(true));
    expect(describeStep(steps[0]!)).toBe('1 rows · 4 ms');
    expect(describeStep(steps[1]!)).toContain('syntax error');
    expect(describeStep(steps[2]!)).toBe('skipped');
  });
});
