<script lang="ts">
  import type { CompareForm } from './compare.svelte';
  import { t } from './i18n/index.svelte';
  import type { MessageKey } from './i18n/en';
  import type { DiffChange, DiffKind } from './types';

  interface Props {
    form: CompareForm;
  }
  let { form }: Props = $props();

  const KIND_LABEL: Record<DiffKind, MessageKey> = {
    sequence: 'cmp.kind.sequence',
    routine: 'cmp.kind.routine',
    table: 'cmp.kind.table',
    column: 'cmp.kind.column',
    constraint: 'cmp.kind.constraint',
    index: 'cmp.kind.index',
    view: 'cmp.kind.view',
    trigger: 'cmp.kind.trigger',
  };
  const CHANGE_LABEL: Record<DiffChange, MessageKey> = {
    only_in_source: 'cmp.onlySource',
    only_in_target: 'cmp.onlyTarget',
    different: 'cmp.different',
  };
</script>

{#each form.groups as group (group.kind)}
  <section>
    <h3>{t(KIND_LABEL[group.kind])} <span class="muted">({group.items.length})</span></h3>
    <ul>
      {#each group.items as item (item.id)}
        <li>
          <label class="line">
            <input
              type="checkbox"
              checked={form.ticked.includes(item.id)}
              onchange={() => form.toggle(item.id)}
            />
            <span class="badge" class:removes={item.destructive}>
              {t(CHANGE_LABEL[item.change])}
            </span>
            <span class="name">{item.table ? `${item.table}.` : ''}{item.name}</span>
            {#if item.destructive}<span class="removes">{t('cmp.removes')}</span>{/if}
          </label>
          {#if item.source || item.target}
            <details>
              <summary>{t('cmp.definitions')}</summary>
              <div class="sides">
                <div>
                  <h4>{t('cmp.inSource')}</h4>
                  <pre>{item.source ?? '—'}</pre>
                </div>
                <div>
                  <h4>{t('cmp.inTarget')}</h4>
                  <pre>{item.target ?? '—'}</pre>
                </div>
              </div>
            </details>
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/each}

<style>
  h3 {
    margin: var(--space-3) 0 var(--space-1);
    font-size: var(--size-base);
  }
  h4 {
    margin: 0;
    font-size: var(--size-small);
    color: var(--text-muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    border-bottom: 1px solid var(--border-subtle);
    padding: var(--space-1) 0;
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-height: var(--row-height);
  }
  .name {
    font-family: var(--font-code);
  }
  .badge {
    font-size: var(--size-small);
    color: var(--text-muted);
  }
  .badge.removes,
  span.removes {
    color: var(--danger);
  }
  .muted {
    color: var(--text-muted);
  }
  summary {
    cursor: pointer;
    color: var(--text-muted);
    font-size: var(--size-small);
    padding-left: var(--space-5);
  }
  .sides {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
    padding: var(--space-2) 0 var(--space-2) var(--space-5);
  }
  pre {
    margin: 0;
    font-family: var(--font-code);
    font-size: var(--size-small);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    background: var(--bg-hover);
    border-radius: var(--radius-sm);
    padding: var(--space-2);
    max-height: 12em;
    overflow: auto;
  }
</style>
