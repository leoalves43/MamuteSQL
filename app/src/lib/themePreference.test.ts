import { describe, expect, it } from 'vitest';
import { parseTheme, themeAttribute } from './themePreference';

describe('parseTheme', () => {
  it('accepts the three choices and falls back to system for anything else', () => {
    expect(parseTheme('light')).toBe('light');
    expect(parseTheme('dark')).toBe('dark');
    expect(parseTheme('system')).toBe('system');
    expect(parseTheme(null)).toBe('system');
    expect(parseTheme('purple')).toBe('system');
  });
});

describe('themeAttribute', () => {
  it('leaves the attribute off for system so the OS theme applies', () => {
    expect(themeAttribute('system')).toBeNull();
    expect(themeAttribute('dark')).toBe('dark');
    expect(themeAttribute('light')).toBe('light');
  });
});
