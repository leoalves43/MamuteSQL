<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './api';
  import ColumnDialog from './ColumnDialog.svelte';
  import DropColumnDialog from './DropColumnDialog.svelte';
  import type { ColumnBackend } from './columnForm.svelte';
  import type { ColumnDef, ColumnRequest } from './types';

  interface Props {
    request: ColumnRequest;
    serverId: string;
    database: string;
    schema: string;
    table: string;
    session: () => Promise<string>;
    production: boolean;
    ondone: () => void;
    onclose: () => void;
    onfailure: (message: string) => void;
  }
  let {
    request,
    serverId,
    database,
    schema,
    table,
    session,
    production,
    ondone,
    onclose,
    onfailure,
  }: Props = $props();

  const backend: ColumnBackend = {
    script: async (change) => api.columnChangeScript(await session(), schema, table, change),
    apply: (change) => api.applyColumnChange(serverId, database, schema, table, change),
    dependents: async (column) => api.columnDependents(await session(), schema, table, column),
  };

  /** A change starts from the full definition, which the field list does not carry. */
  let current = $state.raw<ColumnDef | null>(null);

  onMount(async () => {
    if (request.kind !== 'change') return;
    try {
      const definition = await api.tableDefinition(await session(), schema, table);
      current = definition.columns.find((column) => column.name === request.column) ?? null;
      if (!current) onfailure(`column ${request.column} is not in ${schema}.${table}`);
    } catch (failure) {
      onfailure(String(failure));
    }
  });
</script>

{#if request.kind === 'drop'}
  <DropColumnDialog {backend} column={request.column} {ondone} oncancel={onclose} />
{:else if request.kind === 'add' || current}
  <ColumnDialog {backend} {schema} {table} {current} {production} {ondone} oncancel={onclose} />
{/if}
