// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { tabOutOfEditor } from './tabOut';

describe('the Tab that leaves the editor', () => {
  const pane = (results: string) => {
    document.body.innerHTML = `<button id="menu">File</button><section>
      <div class="toolbar"><button id="run">Run</button></div><div id="editor"></div>${results}
    </section>`;
    return document.querySelector('section')!;
  };
  const tab = (target: HTMLElement, init: KeyboardEventInit = {}) => {
    const event = new KeyboardEvent('keydown', { key: 'Tab', cancelable: true, ...init });
    tabOutOfEditor(event, target);
    return event;
  };

  it('goes to Run when there is no result', () => {
    tab(pane(''));
    expect(document.activeElement?.id).toBe('run');
  });

  it('goes to the result when there is one', () => {
    tab(pane('<div class="results"><button id="export">Export</button></div>'));
    expect(document.activeElement?.id).toBe('export');
  });

  it('leaves Shift+Tab and the indenting Tab alone', () => {
    const target = pane('');
    expect(tab(target, { shiftKey: true }).defaultPrevented).toBe(false);
    const used = new KeyboardEvent('keydown', { key: 'Tab', cancelable: true });
    used.preventDefault();
    tabOutOfEditor(used, target);
    expect(document.activeElement).toBe(document.body);
  });
});
