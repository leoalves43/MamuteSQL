// Spec 013, AC98: typing on an object of the sidebar filters the list, as in DBeaver.

const TYPED = /^[\p{L}\p{N}_]$/u;

export interface KeyPress {
  key: string;
  ctrlKey: boolean;
  altKey: boolean;
  metaKey: boolean;
}

/**
 * The filter after `press`, or null when the key is not for filtering. Space and Enter stay
 * with the focused item: `typedFilter('ab', { key: 'c', ... }) // 'abc'`.
 */
export function typedFilter(filter: string, press: KeyPress): string | null {
  if (press.ctrlKey || press.altKey || press.metaKey) return null;
  if (TYPED.test(press.key)) return filter + press.key;
  if (filter === '') return null;
  if (press.key === 'Backspace') return filter.slice(0, -1);
  return press.key === 'Escape' ? '' : null;
}
