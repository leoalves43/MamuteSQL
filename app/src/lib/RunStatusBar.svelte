<script lang="ts">
  import { t } from './i18n/index.svelte';
  import RunningIndicator from './RunningIndicator.svelte';
  import { describeRun, type FinishedRun } from './runStatus';

  interface Props {
    /** Set while something runs. */
    since: number | null;
    /** Total time of the last script, when a script is on screen. */
    scriptMs: number | null;
    finished: FinishedRun | null;
  }
  let { since, scriptMs, finished }: Props = $props();
</script>

<footer class="statusbar muted">
  {#if since !== null}
    <RunningIndicator {since} />
  {:else if scriptMs !== null}
    {t('q.scriptDone', { ms: scriptMs })}
  {:else if finished}
    {describeRun(finished)}
  {/if}
</footer>

<style>
  .statusbar {
    min-height: 1.6em;
    padding: var(--space-1) var(--space-3);
    border-top: 1px solid var(--border-subtle);
    font-size: var(--size-small);
  }
</style>
