<script lang="ts">
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import type { CatalogObject, Privilege, PrivilegeGrant, RoleDef } from './types';

  interface Props {
    object: CatalogObject;
    connect: () => Promise<string>;
    onscript: (title: string, sql: string) => void;
    onclose: () => void;
  }
  let { object, connect, onscript, onclose }: Props = $props();

  // The server rejects privileges that do not fit the kind; offering only valid ones avoids that.
  const TABLE_PRIVILEGES: Privilege[] = [
    'select',
    'insert',
    'update',
    'delete',
    'truncate',
    'references',
    'trigger',
  ];
  const VIEW_PRIVILEGES: Privilege[] = ['select', 'insert', 'update', 'delete', 'trigger'];
  const SEQUENCE_PRIVILEGES: Privilege[] = ['usage', 'select', 'update'];

  function offered(kind: CatalogObject['kind']): Privilege[] {
    if (kind === 'sequence') return SEQUENCE_PRIVILEGES;
    return kind === 'table' ? TABLE_PRIVILEGES : VIEW_PRIVILEGES;
  }

  let held = $state<PrivilegeGrant[]>([]);
  let roles = $state<RoleDef[]>([]);
  let grantee = $state('');
  let chosen = $state<Privilege[]>([]);
  let error = $state('');

  $effect(() => {
    connect()
      .then(async (id) => {
        held = await api.objectPrivileges(id, object.schema, object.name);
        roles = await api.listRoles(id);
      })
      .catch((failure) => (error = String(failure)));
  });

  function toggle(privilege: Privilege) {
    chosen = chosen.includes(privilege)
      ? chosen.filter((p) => p !== privilege)
      : [...chosen, privilege];
  }

  async function generate(grant: boolean) {
    try {
      const script = await api.grantScript({
        schema: object.schema,
        name: object.name,
        kind: object.kind,
        grantee: grantee || null,
        privileges: chosen,
        grant,
      });
      onscript(t('gr.tabScript', { name: object.name }), script.sql);
    } catch (failure) {
      error = String(failure);
    }
  }
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('gr.aria')}>
  <div class="dialog">
    <h2>{t('gr.title', { name: `${object.schema}.${object.name}` })}</h2>
    {#if error}<p class="error">{error}</p>{/if}
    <h3>{t('gr.current')}</h3>
    {#if held.length === 0}<p class="muted">{t('gr.none')}</p>{/if}
    <ul>
      {#each held as grant (grant.grantee + grant.privilege)}
        <li>
          {grant.grantee}: {grant.privilege}
          {#if grant.grantable}<span class="muted">({t('gr.grantable')})</span>{/if}
        </li>
      {/each}
    </ul>
    <label>
      {t('gr.grantee')}
      <select bind:value={grantee}>
        <option value="">{t('gr.public')}</option>
        {#each roles as role (role.name)}<option value={role.name}>{role.name}</option>{/each}
      </select>
    </label>
    <div class="row wrap">
      {#each offered(object.kind) as privilege (privilege)}
        <label class="check">
          <input
            type="checkbox"
            checked={chosen.includes(privilege)}
            onchange={() => toggle(privilege)}
          />
          {privilege.toUpperCase()}
        </label>
      {/each}
    </div>
    {#if chosen.length === 0}<p class="muted">{t('gr.privilegesNeeded')}</p>{/if}
    <div class="row end">
      <button onclick={onclose}>{t('common.close')}</button>
      <button disabled={chosen.length === 0} onclick={() => generate(false)}>
        {t('gr.revoke')}
      </button>
      <button class="primary" disabled={chosen.length === 0} onclick={() => generate(true)}>
        {t('gr.grant')}
      </button>
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: var(--sobreposicao);
    display: grid;
    place-items: center;
    z-index: 3;
  }
  .dialog {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-4);
    width: min(560px, 92vw);
    max-height: 85vh;
    overflow: auto;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2,
  h3 {
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 18vh;
    overflow: auto;
    font-family: var(--font-code);
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
  .wrap {
    flex-wrap: wrap;
  }
  .end {
    justify-content: flex-end;
  }
  .muted {
    color: var(--text-muted);
    margin: 0;
  }
  .error {
    color: var(--danger);
  }
</style>
