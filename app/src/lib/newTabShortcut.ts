/** Ctrl+N (Cmd+N on macOS), the pgManager shortcut for a new query. */
export const NEW_QUERY_KEY = 'Mod-n';

/**
 * True when `event` asks for a new query and nothing else handled it first.
 *
 * if (asksNewQuery(event)) openQuery();
 */
export function asksNewQuery(event: KeyboardEvent): boolean {
  if (event.defaultPrevented || event.shiftKey || event.altKey) return false;
  return (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'n';
}
