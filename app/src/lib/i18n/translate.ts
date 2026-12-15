export type Locale = 'en' | 'pt-BR';

export const LOCALES: { id: Locale; label: string }[] = [
  { id: 'en', label: 'English' },
  { id: 'pt-BR', label: 'Português (Brasil)' },
];

export type Dictionary = Record<string, string>;
export type Variables = Record<string, string | number>;

/** A stored choice wins; otherwise any Portuguese browser language gets pt-BR, the rest English. */
export function detectLocale(stored: string | null, browserLanguage: string | undefined): Locale {
  if (stored === 'en' || stored === 'pt-BR') return stored;
  return browserLanguage?.toLowerCase().startsWith('pt') ? 'pt-BR' : 'en';
}

/**
 * Looks `key` up and fills `{name}` placeholders. A missing key returns the key itself, so a
 * gap is visible on screen instead of blank. Example: `translate(d, 'rows', { count: 3 })`.
 */
export function translate(dictionary: Dictionary, key: string, variables: Variables = {}): string {
  const template = dictionary[key] ?? key;
  return template.replace(/\{(\w+)\}/g, (match, name: string) =>
    name in variables ? String(variables[name]) : match,
  );
}
