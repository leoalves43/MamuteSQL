<script lang="ts">
  import DropdownMenu from './DropdownMenu.svelte';
  import { t } from './i18n/index.svelte';
  import type { MenuEntry } from './menu';
  import { pathLabel, promoteSchema, removeSchema } from './searchPath';

  interface Props {
    path: string[];
    schemas: string[];
    onchange: (path: string[]) => void;
  }
  let { path, schemas, onchange }: Props = $props();

  // Checked entries are the current path (selecting one removes it); the rest make a schema current.
  const entries = $derived<MenuEntry[]>([
    ...(path.length > 0
      ? [
          { kind: 'heading', label: t('sp.inPath') } as MenuEntry,
          ...path.map((schema): MenuEntry => ({
            kind: 'item',
            id: `in-${schema}`,
            label: schema,
            checked: true,
            onselect: () => onchange(removeSchema(path, schema)),
          })),
          { kind: 'separator' } as MenuEntry,
        ]
      : []),
    { kind: 'heading', label: t('sp.makeCurrent') },
    ...schemas.map((schema): MenuEntry => ({
      kind: 'item',
      id: `make-${schema}`,
      label: schema,
      onselect: () => onchange(promoteSchema(path, schema)),
    })),
  ]);
</script>

<DropdownMenu {entries} ariaLabel={t('sp.title')} align="end">
  <span class="label">{t('sp.label', { path: pathLabel(path) })} ▾</span>
</DropdownMenu>

<style>
  .label {
    display: inline-block;
    max-width: 14rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    vertical-align: bottom;
  }
</style>
