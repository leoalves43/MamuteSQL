export interface Keybindings {
  run: string;
  format: string;
}

export const DEFAULT_KEYBINDINGS: Keybindings = { run: 'Mod-Enter', format: 'Mod-Alt-l' };

const STORAGE_KEY = 'mamutesql.keybindings';
const KEY_SHAPE = /^(?:(?:Mod|Ctrl|Alt|Shift|Meta)-)*[^\s-]+$/;

/** Throws when a binding is not CodeMirror key syntax (e.g. `Mod-Alt-l`) or two actions collide. */
export function validateKeybindings(keys: Keybindings): Keybindings {
  for (const [action, key] of Object.entries(keys)) {
    if (!KEY_SHAPE.test(key)) {
      throw new Error(
        `Invalid key "${key}" for ${action}; expected modifiers then a key, like "Mod-Alt-l"`,
      );
    }
  }
  if (keys.run === keys.format) {
    throw new Error(
      `Run and format cannot share the key "${keys.run}"; expected two different keys`,
    );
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
