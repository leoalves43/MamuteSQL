export type ThemePreference = 'system' | 'light' | 'dark';

export const THEME_PREFERENCES: ThemePreference[] = ['system', 'light', 'dark'];
export const THEME_STORAGE_KEY = 'mamutesql.theme';

/** Anything unknown (corrupt or foreign storage) falls back to following the system. */
export function parseTheme(stored: string | null): ThemePreference {
  return THEME_PREFERENCES.find((option) => option === stored) ?? 'system';
}

/** The `data-theme` value to set on <html>; null removes it so the system theme applies. */
export function themeAttribute(preference: ThemePreference): 'light' | 'dark' | null {
  return preference === 'system' ? null : preference;
}
