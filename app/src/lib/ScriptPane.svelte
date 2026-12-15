<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { api } from './api';
  import ScriptExplorer from './ScriptExplorer.svelte';
  import { initialSteps, runScript, type ScriptStep } from './scriptRun';
  import type { LogEntry } from './queryLog';
  import type { ParamValue } from './types';
  import VirtualGrid from './VirtualGrid.svelte';

  interface Props {
    connect: () => Promise<string>;
    prefix: string;
    /** Highlights the statement in the editor. */
    onfocusstatement: (from: number, to: number) => void;
    onlogged: (entry: LogEntry) => void;
  }
  let { connect, prefix, onfocusstatement, onlogged }: Props = $props();

  let steps = $state<ScriptStep[]>([]);
  let selected = $state(0);
  let stopOnError = $state(true);
  let cancelled = false;

  let current = $derived(steps[selected]);

  /** Runs `sql` statement by statement; resolves when every step is done, failed or skipped. */
  export async function run(sql: string, values: Record<string, ParamValue>): Promise<void> {
    cancelled = false;
    const id = await connect();
    steps = initialSteps(await api.splitScript(sql));
    selected = 0;
    await runScript(
      steps,
      async (text) => {
        const startedAt = Date.now();
        try {
          const outcome = await api.runQuery(id, text, prefix, values);
          onlogged({ sql: text, at: startedAt, elapsedMs: outcome.elapsed_ms, ok: true });
          return outcome;
        } catch (failure) {
          onlogged({ sql: text, at: startedAt, elapsedMs: Date.now() - startedAt, ok: false });
          throw failure;
        }
      },
      {
        stopOnError,
        isCancelled: () => cancelled,
        onUpdate: (latest) => (steps = [...latest]),
      },
    );
    const failed = steps.findIndex((step) => step.status === 'error');
    if (failed >= 0) select(failed);
  }

  export function cancel() {
    cancelled = true;
  }

  function select(index: number) {
    selected = index;
    const span = steps[index]?.span;
    if (span) onfocusstatement(span.from, span.to);
  }
</script>

<div class="pane">
  <label class="check">
    <input type="checkbox" bind:checked={stopOnError} />
    {t('sc.stopOnError')}
  </label>
  <ScriptExplorer {steps} {selected} onselect={select} />
  {#if current?.status === 'error'}
    <pre class="error">{current.error}</pre>
  {:else if current?.set && current.set.columns.length > 0}
    <VirtualGrid columns={current.set.columns} rows={current.set.rows} />
  {/if}
</div>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    flex: 1 1 0;
    min-height: 0;
  }
  .check {
    padding: var(--space-1) var(--space-2);
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
    margin: 0;
    padding: var(--space-2);
    white-space: pre-wrap;
  }
</style>
