import type { QueryOutcome, ResultSet, StatementSpan } from './types';
import { t } from './i18n/index.svelte';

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
  if (step.status === 'pending' || step.status === 'running' || step.status === 'skipped') {
    return t(`sc.${step.status}`);
  }
  const set = step.set ?? { columns: [], rows: [], rows_affected: 0 };
  const ms = step.elapsedMs ?? 0;
  const returns = set.columns.length > 0;
  const count = returns ? set.rows.length : set.rows_affected;
  if (count === 1) return t(returns ? 'sc.oneRow' : 'sc.oneAffected', { ms });
  return t(returns ? 'sc.rows' : 'sc.affected', { count, ms });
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
