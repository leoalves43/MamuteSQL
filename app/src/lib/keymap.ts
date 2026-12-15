import { t } from './i18n/index.svelte';

export interface Keybindings {
  run: string;
  format: string;
}

export const DEFAULT_KEYBINDINGS: Keybindings = { run: 'F9', format: 'Mod-Shift-f' };

const STORAGE_KEY = 'mamutesql.keybindings';
const KEY_SHAPE = /^(?:(?:Mod|Ctrl|Alt|Shift|Meta)-)*[^\s-]+$/;

/** Throws when a binding is not CodeMirror key syntax (e.g. `Mod-Alt-l`) or two actions collide. */
export function validateKeybindings(keys: Keybindings): Keybindings {
  for (const [action, key] of Object.entries(keys)) {
    if (!KEY_SHAPE.test(key)) {
      throw new Error(t('km.invalidKey', { key: keyLabel(key), action }));
    }
  }
  if (keys.run === keys.format) {
    throw new Error(t('km.sameKey', { key: keyLabel(keys.run) }));
  }
  return keys;
}

export function loadKeybindings(storage: Pick<Storage, 'getItem'>): Keybindings {
  const raw = storage.getItem(STORAGE_KEY);
  if (raw === null) return DEFAULT_KEYBINDINGS;
  try {
    return validateKeybindings({ ...DEFAULT_KEYBINDINGS, ...JSON.parse(raw) });
  } catch {
    return DEFAULT_KEYBINDINGS;
  }
}

export function saveKeybindings(storage: Pick<Storage, 'setItem'>, keys: Keybindings): void {
  storage.setItem(STORAGE_KEY, JSON.stringify(validateKeybindings(keys)));
}

/** Human-readable form of a CodeMirror binding: `Mod-Enter` becomes `Ctrl+Enter`, `F9` stays `F9`. */
export function keyLabel(binding: string): string {
  return binding
    .split('-')
    .map((part) => (part === 'Mod' ? 'Ctrl' : part.length === 1 ? part.toUpperCase() : part))
    .join('+');
}

/**
 * Reads what the user typed (`Ctrl+Alt+L`, `F9`) into CodeMirror syntax (`Mod-Alt-l`).
 * Ctrl becomes Mod so the same binding is Cmd on macOS; text without `+` is already in editor syntax.
 */
export function parseKeyLabel(text: string): string {
  const typed = text.trim();
  if (!typed.includes('+')) return typed;
  return typed
    .split('+')
    .map((part) =>
      part.toLowerCase() === 'ctrl' ? 'Mod' : part.length === 1 ? part.toLowerCase() : part,
    )
    .join('-');
}
