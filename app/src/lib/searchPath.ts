import { t } from './i18n/index.svelte';

// Pure helpers for the "current schema" picker (search_path).

/** Clicking a schema makes it the first one searched; the rest keep their order. */
export function promoteSchema(path: string[], schema: string): string[] {
  return [schema, ...path.filter((entry) => entry !== schema)];
}

export function removeSchema(path: string[], schema: string): string[] {
  return path.filter((entry) => entry !== schema);
}

/** `$user` is only a real schema when one named after the user exists, so it is filtered like any other. */
export function loadableSchemas(path: string[], existing: string[]): string[] {
  return path.filter((schema) => existing.includes(schema));
}

export function pathLabel(path: string[]): string {
  return path.length === 0 ? t('sp.default') : path.join(', ');
}
