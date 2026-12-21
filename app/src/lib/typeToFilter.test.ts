import { describe, expect, it } from 'vitest';
import { typedFilter } from './typeToFilter';

const press = (key: string, ctrlKey = false) => ({ key, ctrlKey, altKey: false, metaKey: false });

describe('type to filter', () => {
  it('adds letters, digits and underscore', () => {
    expect(typedFilter('grh', press('_'))).toBe('grh_');
    expect(typedFilter('', press('ç'))).toBe('ç');
  });

  it('edits with Backspace and Escape only when there is text', () => {
    expect(typedFilter('ab', press('Backspace'))).toBe('a');
    expect(typedFilter('ab', press('Escape'))).toBe('');
    expect(typedFilter('', press('Escape'))).toBeNull();
  });

  it('leaves shortcuts, Space, Enter and arrows alone', () => {
    for (const key of [' ', 'Enter', 'ArrowDown', 'Tab', 'F9']) {
      expect(typedFilter('a', press(key))).toBeNull();
    }
    expect(typedFilter('a', press('c', true))).toBeNull();
  });
});
