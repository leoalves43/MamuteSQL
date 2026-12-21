// Spec 013, AC99: the webview's own menu offers Back, Forward and Reload, and reloading
// throws away unsaved work. It stays only where it offers copy and paste.
const TEXT_ENTRY = 'input, textarea, [contenteditable="true"]';

export function keepsNativeMenu(target: EventTarget | null): boolean {
  const element = target as { closest?: (selector: string) => unknown } | null;
  return !!element?.closest?.(TEXT_ENTRY);
}

/** Menus of our own call `preventDefault` themselves; this covers everywhere else. */
export function disableNativeMenu(page: Pick<Document, 'addEventListener'>): void {
  page.addEventListener('contextmenu', (event) => {
    if (!keepsNativeMenu(event.target)) event.preventDefault();
  });
}
