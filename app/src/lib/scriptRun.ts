import type { QueryOutcome, ResultSet, StatementSpan } from './types';

export type StepStatus = 'pending' | 'running' | 'ok' | 'error' | 'skipped';

export interface ScriptStep {
  span: StatementSpan;
  status: StepStatus;
  elapsedMs: number | null;
  set: ResultSet | null;
  error: string;
}

export interface ScriptOptions {
  stopOnError: boolean;
  /** Called after every state change so the UI can repaint progress. */
  onUpdate: (steps: ScriptStep[]) => void;
  isCancelled: () => boolean;
}

export function initialSteps(spans: StatementSpan[]): ScriptStep[] {
  return spans.map((span) => ({ span, status: 'pending', elapsedMs: null, set: null, error: '' }));
}

/** One-line summary shown next to a statement in the explorer. */
export function describeStep(step: ScriptStep): string {
  if (step.status === 'error') return step.error;
  if (step.status !== 'ok' || !step.set) return step.status;
  const { set } = step;
  const count = set.columns.length ? `${set.rows.length} rows` : `${set.rows_affected} affected`;
  return `${count} · ${step.elapsedMs} ms`;
}

async function runStep(step: ScriptStep, runOne: (text: string) => Promise<QueryOutcome>) {
  step.status = 'running';
  try {
    const outcome = await runOne(step.span.text);
    step.set = outcome.sets[0] ?? null;
    step.elapsedMs = outcome.elapsed_ms;
    step.status = 'ok';
  } catch (failure) {
    step.error = String(failure);
    step.status = 'error';
  }
}

/**
 * Runs statements one at a time, in order. After a failure (with `stopOnError`) or a cancel the
 * rest are marked skipped, never run. Mutates and returns `steps`.
 */
export async function runScript(
  steps: ScriptStep[],
  runOne: (text: string) => Promise<QueryOutcome>,
  options: ScriptOptions,
): Promise<ScriptStep[]> {
  let halted = false;
  for (const step of steps) {
    if (halted || options.isCancelled()) {
      step.status = 'skipped';
      halted = true;
    } else {
      options.onUpdate(steps);
      await runStep(step, runOne);
      halted = step.status === 'error' && options.stopOnError;
    }
    options.onUpdate(steps);
  }
  return steps;
}
