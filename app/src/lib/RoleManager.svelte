<script lang="ts">
  import { api } from './api';
  import { t } from './i18n/index.svelte';
  import type { RoleDef, RoleOperation } from './types';

  interface Props {
    connect: () => Promise<string>;
    /** Opens the generated script in a tab; nothing is executed here. */
    onscript: (title: string, sql: string) => void;
    onclose: () => void;
  }
  let { connect, onscript, onclose }: Props = $props();

  const BLANK: RoleDef = {
    name: '',
    can_login: true,
    superuser: false,
    create_db: false,
    create_role: false,
    member_of: [],
  };

  let roles = $state<RoleDef[]>([]);
  let loaded = $state(false);
  let original = $state<RoleDef | null>(null);
  let draft = $state<RoleDef>({ ...BLANK });
  let otherRole = $state('');
  let error = $state('');

  $effect(() => {
    connect()
      .then((id) => api.listRoles(id))
      .then((found) => {
        roles = found;
        loaded = true;
      })
      .catch((failure) => (error = String(failure)));
  });

  function startNew() {
    original = null;
    draft = { ...BLANK };
  }

  function startEdit(role: RoleDef) {
    original = role;
    draft = { ...role };
  }

  async function emit(operation: RoleOperation, name: string) {
    try {
      const script = await api.roleScript(operation);
      onscript(t('rl.tabScript', { name }), script.sql);
    } catch (failure) {
      error = String(failure);
    }
  }

  const saveDraft = () =>
    emit(
      original ? { op: 'alter', before: original, after: draft } : { op: 'create', role: draft },
      draft.name,
    );

  const membership = (grant: boolean) =>
    original && otherRole
      ? emit({ op: 'membership', role: otherRole, member: original.name, grant }, original.name)
      : undefined;
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t('rl.aria')}>
  <div class="dialog">
    <h2>{t('rl.title')}</h2>
    {#if error}<p class="error">{error}</p>{/if}
    {#if loaded && roles.length === 0}<p class="muted">{t('rl.empty')}</p>{/if}
    <ul>
      {#each roles as role (role.name)}
        <li>
          <button class:active={original?.name === role.name} onclick={() => startEdit(role)}>
            {role.name}
          </button>
          {#if role.member_of.length > 0}
            <span class="muted">{t('rl.memberOf', { roles: role.member_of.join(', ') })}</span>
          {/if}
          <button onclick={() => emit({ op: 'drop', name: role.name }, role.name)}>
            {t('rl.drop')}
          </button>
        </li>
      {/each}
    </ul>
    <div class="row"><button onclick={startNew}>{t('rl.new')}</button></div>
    <label>
      {t('rl.name')}
      <input bind:value={draft.name} disabled={original !== null} />
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={draft.can_login} />
      {t('rl.login')}
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={draft.superuser} />
      {t('rl.superuser')}
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={draft.create_db} />
      {t('rl.createDb')}
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={draft.create_role} />
      {t('rl.createRole')}
    </label>
    <p class="muted">{t('rl.passwordNote')}</p>
    {#if original}
      <div class="row">
        <select bind:value={otherRole} aria-label={t('rl.membership')}>
          <option value="">{t('rl.pickRole')}</option>
          {#each roles.filter((r) => r.name !== original?.name) as role (role.name)}
            <option value={role.name}>{role.name}</option>
          {/each}
        </select>
        <button disabled={!otherRole} onclick={() => membership(true)}>
          {t('rl.grantMember')}
        </button>
        <button disabled={!otherRole} onclick={() => membership(false)}>
          {t('rl.revokeMember')}
        </button>
      </div>
    {/if}
    <div class="row end">
      <button onclick={onclose}>{t('common.close')}</button>
      <button class="primary" disabled={!draft.name.trim()} onclick={saveDraft}>
        {t('rl.script')}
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
    width: min(600px, 92vw);
    max-height: 85vh;
    overflow: auto;
    background: var(--bg-raised);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  h2 {
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 20vh;
    overflow: auto;
  }
  li {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
  .end {
    justify-content: flex-end;
  }
  .active {
    color: var(--accent-primary);
  }
  .muted {
    color: var(--text-muted);
    margin: 0;
  }
  .error {
    color: var(--danger);
  }
</style>
