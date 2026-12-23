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

describe('Enter in indented code', () => {
  const enter = (doc: string, at = doc.length) => {
    const host = document.body.appendChild(document.createElement('div'));
    const nothing = () => {};
    const handle = createEditor(host, {
      doc,
      keys: { run: 'F9', format: 'Mod-Shift-f' },
      onChange: nothing,
      onRun: nothing,
      onFormat: nothing,
    });
    handle.select(at, at);
    const init = { key: 'Enter', keyCode: 13, bubbles: true, cancelable: true };
    host.querySelector('.cm-content')?.dispatchEvent(new KeyboardEvent('keydown', init));
    return handle.text();
  };

  it('starts the new line at the same indentation', () => {
    expect(enter('select a,\n    b,')).toBe('select a,\n    b,\n    ');
    expect(enter('where x\n\t\tand y')).toBe('where x\n\t\tand y\n\t\t');
    expect(enter('select *\n  from (\n    select 1')).toBe(
      'select *\n  from (\n    select 1\n    ',
    );
  });

  it('leaves an unindented line unindented', () => {
    expect(enter('select 1')).toBe('select 1\n');
  });
});
