import { describe, expect, it } from 'vitest';
import { disableNativeMenu, keepsNativeMenu } from './nativeMenu';

const inside = (match: boolean) => ({ closest: () => (match ? {} : null) });

describe('webview menu', () => {
  it('is kept only on text entry', () => {
    expect(keepsNativeMenu(inside(true) as unknown as EventTarget)).toBe(true);
    expect(keepsNativeMenu(inside(false) as unknown as EventTarget)).toBe(false);
    expect(keepsNativeMenu(null)).toBe(false);
  });

  it('is stopped elsewhere', () => {
    let listener: (event: unknown) => void = () => {};
    const page = { addEventListener: (_: string, run: typeof listener) => (listener = run) };
    disableNativeMenu(page as unknown as Document);
    let stopped = 0;
    listener({ target: inside(false), preventDefault: () => stopped++ });
    listener({ target: inside(true), preventDefault: () => stopped++ });
    expect(stopped).toBe(1);
  });
});
