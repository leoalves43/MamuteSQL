// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { createEditor } from './editor';

// jsdom has no layout; CodeMirror only needs the calls to exist.
Range.prototype.getClientRects = () => [] as unknown as DOMRectList;

describe('leaving the editor with the keyboard', () => {
  const press = (editor: HTMLElement, key: string, keyCode: number) => {
    const event = new KeyboardEvent('keydown', { key, keyCode, bubbles: true, cancelable: true });
    editor.querySelector('.cm-content')?.dispatchEvent(event);
    // Not prevented means the browser gets the key and moves the focus.
    return !event.defaultPrevented;
  };
  const open = (doc: string) => {
    const host = document.body.appendChild(document.createElement('div'));
    const keys = { run: 'F9', format: 'Mod-Shift-f' };
    const nothing = () => {};
    const handle = createEditor(host, {
      doc,
      keys,
      onChange: nothing,
      onRun: nothing,
      onFormat: nothing,
    });
    return { host, handle };
  };

  it('Tab alone stays in the editor', () => {
    const { host } = open('select 1');
    expect(press(host, 'Tab', 9)).toBe(false);
  });

  it('Esc then Tab moves on, even when Esc first collapsed a selection', () => {
    const { host, handle } = open('select 1');
    handle.select(0, 6);
    press(host, 'Escape', 27);
    expect(press(host, 'Tab', 9)).toBe(true);
  });
});
