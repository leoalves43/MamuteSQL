<script lang="ts">
  import { t } from './i18n/index.svelte';
  import type { Environment } from './types';

  interface Props {
    environment?: Environment;
    readOnly: boolean;
  }
  let { environment, readOnly }: Props = $props();
</script>

{#if environment && environment !== 'dev'}<span class="badge {environment}">
    {t(`conn.env.${environment}`)}
  </span>{/if}
{#if readOnly}<span class="badge readonly">{t('q.readOnly')}</span>{/if}

<style>
  .badge {
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    text-transform: uppercase;
    font-size: 11px;
  }
  .badge.prod {
    color: var(--env-prod);
    border-color: var(--env-prod);
  }
  .badge.staging {
    color: var(--env-staging);
    border-color: var(--env-staging);
  }
  .badge.readonly {
    color: var(--text-muted);
  }
</style>
