/**
 * Where the Tab that leaves the SQL editor lands: the result, or "Run" while there is none. Left to
 * the browser, a tab without result wraps around to the File menu.
 *
 * Example: `host.addEventListener('keydown', (event) => tabOutOfEditor(event, pane))`.
 */
export function tabOutOfEditor(event: KeyboardEvent, pane: HTMLElement): void {
  // The editor prevents the Tab it uses to indent; only the one it lets go gets here unprevented.
  if (event.key !== 'Tab' || event.shiftKey || event.ctrlKey || event.defaultPrevented) return;
  const target =
    pane.querySelector<HTMLElement>(`.results :is(${FOCUSABLE})`) ??
    pane.querySelector<HTMLElement>('.toolbar button:not(:disabled)');
  if (!target) return;
  event.preventDefault();
  target.focus();
}

const FOCUSABLE = 'button:not(:disabled), input:not(:disabled), select, [tabindex="0"]';
