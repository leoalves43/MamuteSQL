import { describe, expect, it } from 'vitest';
import { editorThemeSpec } from './editor';

describe('editor theme', () => {
  it('paints the caret with the text color so it stays visible in dark', () => {
    expect(editorThemeSpec['.cm-content'].caretColor).toBe('var(--cor-texto)');
  });
});
