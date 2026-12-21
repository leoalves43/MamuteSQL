<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from './i18n/index.svelte';
  import { formatElapsed } from './runStatus';

  interface Props {
    /** When the run began, so every indicator of one run shows the same time. */
    since: number;
  }
  let { since }: Props = $props();

  let now = $state(Date.now());
  onMount(() => {
    const timer = setInterval(() => (now = Date.now()), 250);
    return () => clearInterval(timer);
  });
</script>

<span class="running" role="status">
  <span class="spinner" aria-hidden="true"></span>
  {t('q.running')}
  {formatElapsed(Math.max(0, now - since))}
</span>

<style>
  .running {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  .spinner {
    width: 1em;
    height: 1em;
    border: 2px solid var(--cor-borda);
    border-top-color: var(--cor-destaque);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation: none;
    }
  }
</style>
