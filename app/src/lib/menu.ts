export interface MenuAction {
  kind: 'item';
  id: string;
  label: string;
  /** Shows a check mark (radio/checkbox style entries such as the active theme). */
  checked?: boolean;
  disabled?: boolean;
  /** Why it is disabled; shown as a tooltip. */
  hint?: string;
  danger?: boolean;
  onselect: () => void;
}

export interface MenuHeading {
  kind: 'heading';
  label: string;
}

export interface MenuSeparator {
  kind: 'separator';
}

export type MenuEntry = MenuAction | MenuHeading | MenuSeparator;

const isEnabled = (entry: MenuEntry | undefined): boolean =>
  entry?.kind === 'item' && !entry.disabled;

/**
 * Index of the next enabled item moving `step` (1 or -1) from `from`, wrapping around.
 * `from` may be -1 (nothing focused yet). Returns -1 when no item can be focused.
 */
export function nextEnabled(entries: MenuEntry[], from: number, step: 1 | -1): number {
  const count = entries.length;
  // Nothing focused + moving up starts past the end, so the first candidate is the last entry.
  const start = from < 0 && step < 0 ? count : from;
  for (let taken = 1; taken <= count; taken++) {
    const index = (((start + step * taken) % count) + count) % count;
    if (isEnabled(entries[index])) return index;
  }
  return -1;
}

/**
 * Where to put a floating menu of `size` for a trigger at `anchor`, inside `viewport`:
 * below the trigger, flipped above or shifted left when it would overflow.
 */
export function placeMenu(
  anchor: { left: number; right: number; top: number; bottom: number },
  size: { width: number; height: number },
  viewport: { width: number; height: number },
  align: 'start' | 'end',
): { left: number; top: number } {
  const wanted = align === 'end' ? anchor.right - size.width : anchor.left;
  const left = Math.max(0, Math.min(wanted, viewport.width - size.width));
  const fitsBelow = anchor.bottom + size.height <= viewport.height;
  const top = fitsBelow ? anchor.bottom : Math.max(0, anchor.top - size.height);
  return { left, top };
}
