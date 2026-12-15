import {
  parseTheme,
  themeAttribute,
  THEME_STORAGE_KEY,
  type ThemePreference,
} from './themePreference';

const storage = typeof localStorage === 'undefined' ? null : localStorage;

function apply(preference: ThemePreference): void {
  if (typeof document === 'undefined') return;
  const attribute = themeAttribute(preference);
  if (attribute) document.documentElement.dataset.theme = attribute;
  else delete document.documentElement.dataset.theme;
}

let current = $state<ThemePreference>(parseTheme(storage?.getItem(THEME_STORAGE_KEY) ?? null));
apply(current);

export const theme = {
  get value(): ThemePreference {
    return current;
  },
  set(next: ThemePreference): void {
    current = next;
    storage?.setItem(THEME_STORAGE_KEY, next);
    apply(next);
  },
};
