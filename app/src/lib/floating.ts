// The WebKit webview clips fixed elements that live inside the grid's sticky header, so popups
// opened from there have to be moved out of it.
import { placeMenu } from './menu';

/**
 * Svelte action: renders the node as a child of `body`.
 *
 * `<div use:onBody><Dialog /></div>`
 */
export function onBody(node: HTMLElement, body: HTMLElement = document.body) {
  body.appendChild(node);
  return { destroy: () => node.remove() };
}

/**
 * Svelte action: `onBody`, then opens below `anchor`, or above it when it does not fit.
 *
 * `<div use:floatBy={button.getBoundingClientRect()}>…</div>`
 */
export function floatBy(node: HTMLElement, anchor: DOMRect) {
  const mounted = onBody(node);
  const size = { width: node.offsetWidth, height: node.offsetHeight };
  const viewport = { width: window.innerWidth, height: window.innerHeight };
  const { left, top } = placeMenu(anchor, size, viewport, 'start');
  node.style.left = `${left}px`;
  node.style.top = `${top}px`;
  return mounted;
}
