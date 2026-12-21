<script lang="ts">
  import { api } from './api';
  import BackupDialog from './BackupDialog.svelte';
  import RestoreDialog from './RestoreDialog.svelte';
  import { transfer } from './transferRequest.svelte';
  import type { ServerEntry } from './types';

  interface Props {
    /** The saved servers changed: a restored database was registered. */
    onchanged: () => void;
  }
  let { onchanged }: Props = $props();

  const close = () => (transfer.request = null);

  async function register(server: ServerEntry, database: string) {
    if (server.databases.some((entry) => entry.name === database)) return;
    const databases = [...server.databases, { name: database, schemas: ['public'] }];
    await api.saveServer({ ...$state.snapshot(server), databases });
    onchanged();
  }
</script>

{#key transfer.request}
  {#if transfer.request}
    {@const request = transfer.request}
    {#if request.kind === 'backup'}
      <BackupDialog {request} onclose={close} />
    {:else}
      <RestoreDialog
        {request}
        onclose={close}
        oncreated={(database) => void register(request.server, database)}
      />
    {/if}
  {/if}
{/key}
