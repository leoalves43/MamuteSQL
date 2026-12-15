<script lang="ts">
  import { t } from './i18n/index.svelte';
  import { describeStep, type ScriptStep } from './scriptRun';

  interface Props {
    steps: ScriptStep[];
    selected: number;
    onselect: (index: number) => void;
  }
  let { steps, selected, onselect }: Props = $props();

  const MARK = { pending: '·', running: '…', ok: '✓', error: '✗', skipped: '–' } as const;
  const firstLine = (text: string) => text.split('\n').find((line) => line.trim() !== '') ?? '';
</script>

<ol class="explorer" aria-label={t('sc.aria')}>
  {#each steps as step, index}
    <li>
      <button class:active={index === selected} onclick={() => onselect(index)}>
        <span class="mark {step.status}">{MARK[step.status]}</span>
        <span class="text">{index + 1}. {firstLine(step.span.text)}</span>
        <span class="summary" class:failed={step.status === 'error'}>{describeStep(step)}</span>
      </button>
    </li>
  {/each}
</ol>

<style>
  .explorer {
    list-style: none;
    margin: 0;
    padding: 0;
    overflow: auto;
    max-height: 40%;
    border-bottom: 1px solid var(--border-subtle);
    font-family: var(--font-code);
  }
  button {
    display: flex;
    gap: var(--space-2);
    width: 100%;
    text-align: left;
    background: none;
    border: none;
    color: inherit;
    font: inherit;
    padding: 0 var(--space-2);
    line-height: var(--row-height);
  }
  button:hover,
  .active {
    background: var(--bg-hover);
  }
  .text {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .summary {
    color: var(--text-muted);
    max-width: 40%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ok {
    color: var(--accent-primary);
  }
  .error,
  .failed {
    color: var(--danger);
  }
</style>
