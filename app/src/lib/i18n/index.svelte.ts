import { en, type MessageKey } from './en';
import { ptBR } from './pt-BR';
import { detectLocale, translate, type Dictionary, type Locale, type Variables } from './translate';

export { LOCALES, type Locale } from './translate';

const STORAGE_KEY = 'mamutesql.locale';
const DICTIONARIES: Record<Locale, Dictionary> = { en, 'pt-BR': ptBR };

const storage = typeof localStorage === 'undefined' ? null : localStorage;
const browserLanguage = typeof navigator === 'undefined' ? undefined : navigator.language;

let current = $state<Locale>(detectLocale(storage?.getItem(STORAGE_KEY) ?? null, browserLanguage));

if (typeof document !== 'undefined') document.documentElement.lang = current;

export const language = {
  get value(): Locale {
    return current;
  },
  set(next: Locale): void {
    current = next;
    storage?.setItem(STORAGE_KEY, next);
    if (typeof document !== 'undefined') document.documentElement.lang = next;
  },
};

/** Text in the active language; reads reactive state, so templates repaint on a language change. */
export function t(key: MessageKey, variables?: Variables): string {
  return translate(DICTIONARIES[current], key, variables);
}
