import { describe, expect, it } from 'vitest';
import { editingKeymap, editorThemeSpec } from './editor';

describe('editor theme', () => {
  it('paints the caret with the text color so it stays visible in dark', () => {
    expect(editorThemeSpec['.cm-content'].caretColor).toBe('var(--cor-texto)');
  });
});

describe('editor keys', () => {
  it('Tab indents and Shift-Tab outdents instead of leaving the editor', () => {
    const tab = editingKeymap.find((binding) => binding.key === 'Tab');
    expect(tab?.run).toBeTypeOf('function');
    expect(tab?.shift).toBeTypeOf('function');
  });
});
