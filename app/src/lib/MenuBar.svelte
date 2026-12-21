<script lang="ts">
  import type { AppUpdate } from './appUpdate.svelte';
  import DropdownMenu from './DropdownMenu.svelte';
  import { LOCALES, language, t } from './i18n/index.svelte';
  import type { MenuEntry } from './menu';
  import { theme } from './theme.svelte';
  import { THEME_PREFERENCES } from './themePreference';

  interface Props {
    onnewserver: () => void;
    ontransfer: () => void;
    onkeys: () => void;
    onhistory: () => void;
    onabout: () => void;
    update: AppUpdate;
    /** Opens the update dialog; `ask` requests the latest release first. */
    onupdate: (ask: boolean) => void;
  }
  let { onnewserver, ontransfer, onkeys, onhistory, onabout, update, onupdate }: Props = $props();

  const action = (id: string, label: string, onselect: () => void): MenuEntry => ({
    kind: 'item',
    id,
    label,
    onselect,
  });

  const fileMenu = $derived<MenuEntry[]>([
    action('new-server', t('app.newServer'), onnewserver),
    { kind: 'separator' },
    action('transfer', t('app.settingsMenu'), ontransfer),
  ]);

  const editMenu = $derived<MenuEntry[]>([action('keys', t('app.keyMapping'), onkeys)]);

  const helpMenu = $derived<MenuEntry[]>([
    action('update', t('update.check'), () => onupdate(true)),
    {
      kind: 'item',
      id: 'update-auto',
      label: t('update.auto'),
      checked: update.auto,
      onselect: () => update.setAuto(!update.auto),
    },
    { kind: 'separator' },
    action('about', t('menu.about'), onabout),
  ]);

  const viewMenu = $derived<MenuEntry[]>([
    action('history', t('app.history'), onhistory),
    { kind: 'separator' },
    { kind: 'heading', label: t('theme.label') },
    ...THEME_PREFERENCES.map((option): MenuEntry => ({
      kind: 'item',
      id: `theme-${option}`,
      label: t(`theme.${option}`),
      checked: theme.value === option,
      onselect: () => theme.set(option),
    })),
    { kind: 'separator' },
    { kind: 'heading', label: t('app.language') },
    ...LOCALES.map((option): MenuEntry => ({
      kind: 'item',
      id: `lang-${option.id}`,
      label: option.label,
      checked: language.value === option.id,
      onselect: () => language.set(option.id),
    })),
  ]);
</script>

<nav class="bar" aria-label={t('menu.bar')}>
  <DropdownMenu entries={fileMenu} ariaLabel={t('menu.file')} variant="ghost">
    {t('menu.file')}
  </DropdownMenu>
  <DropdownMenu entries={editMenu} ariaLabel={t('menu.edit')} variant="ghost">
    {t('menu.edit')}
  </DropdownMenu>
  <DropdownMenu entries={viewMenu} ariaLabel={t('menu.view')} variant="ghost">
    {t('menu.view')}
  </DropdownMenu>
  <DropdownMenu entries={helpMenu} ariaLabel={t('menu.help')} variant="ghost">
    {t('menu.help')}
  </DropdownMenu>
  {#if update.info}
    <button class="compact notice" onclick={() => onupdate(false)}>
      {t('update.notice', { version: update.info.version })}
    </button>
  {/if}
</nav>

<style>
  .bar {
    display: flex;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-2);
    background: var(--bg-raised);
    border-bottom: 1px solid var(--border-subtle);
  }
  .notice {
    margin-left: auto;
    color: var(--cor-destaque);
    border-color: var(--cor-destaque);
  }
</style>
