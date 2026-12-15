import type { ServerEntry } from './types';

/** Preference keys that travel between machines; anything else in an imported file is ignored. */
export const TRANSFERABLE_KEYS = [
  'mamutesql.locale',
  'mamutesql.theme',
  'mamutesql.keybindings',
  'mamutesql.queryBook',
  'mamutesql.recentObjects',
  'mamutesql.aiProvider',
] as const;

export const BUNDLE_VERSION = 1;

export interface SettingsBundle {
  app: 'mamutesql';
  version: number;
  preferences: Record<string, string>;
  /** Connection entries only: passwords live in the OS keyring and never leave it. */
  servers: ServerEntry[];
}

export function buildBundle(
  storage: Pick<Storage, 'getItem'>,
  servers: ServerEntry[],
): SettingsBundle {
  const preferences: Record<string, string> = {};
  for (const key of TRANSFERABLE_KEYS) {
    const value = storage.getItem(key);
    if (value !== null) preferences[key] = value;
  }
  return { app: 'mamutesql', version: BUNDLE_VERSION, preferences, servers };
}

/** Throws with the offending value when `text` is not a bundle this version understands. */
export function parseBundle(text: string): SettingsBundle {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    throw new Error(`not valid JSON; expected a MamuteSQL settings file, got ${text.slice(0, 40)}`);
  }
  const bundle = raw as Partial<SettingsBundle> | null;
  if (bundle?.app !== 'mamutesql') {
    throw new Error(`app is ${JSON.stringify(bundle?.app)}; expected "mamutesql"`);
  }
  if (bundle.version !== BUNDLE_VERSION) {
    throw new Error(`version is ${String(bundle.version)}; expected ${BUNDLE_VERSION}`);
  }
  return {
    app: 'mamutesql',
    version: BUNDLE_VERSION,
    preferences: onlyKnownStrings(bundle.preferences),
    servers: Array.isArray(bundle.servers) ? bundle.servers.filter(isServerShape) : [],
  };
}

function onlyKnownStrings(raw: unknown): Record<string, string> {
  const kept: Record<string, string> = {};
  if (typeof raw !== 'object' || raw === null) return kept;
  for (const [key, value] of Object.entries(raw)) {
    const known = (TRANSFERABLE_KEYS as readonly string[]).includes(key);
    if (known && typeof value === 'string') kept[key] = value;
  }
  return kept;
}

function isServerShape(value: unknown): value is ServerEntry {
  const server = value as Partial<ServerEntry> | null;
  return (
    typeof server?.id === 'string' &&
    typeof server.host === 'string' &&
    typeof server.port === 'number' &&
    typeof server.user === 'string'
  );
}

export interface ImportPlan {
  newServers: ServerEntry[];
  skippedServers: number;
}

/** Existing servers win: an import never overwrites a connection the user already has. */
export function planImport(bundle: SettingsBundle, existing: ServerEntry[]): ImportPlan {
  const known = new Set(existing.map((server) => server.id));
  const newServers = bundle.servers.filter((server) => !known.has(server.id));
  return { newServers, skippedServers: bundle.servers.length - newServers.length };
}

export function applyPreferences(
  storage: Pick<Storage, 'setItem'>,
  preferences: Record<string, string>,
): void {
  for (const [key, value] of Object.entries(preferences)) storage.setItem(key, value);
}
