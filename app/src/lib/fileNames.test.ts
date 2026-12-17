import { describe, expect, it } from 'vitest';

describe('source file names', () => {
  // Windows and macOS ignore case, so `./foo.svelte` would resolve to `Foo.svelte` there.
  it('do not collide with each other when case is ignored', () => {
    const files = Object.keys(import.meta.glob('./**/*.{ts,svelte}'));
    // An import may drop `.ts`: `x.svelte.ts` is imported as `x.svelte`.
    const specifiers = files.map((file) => file.replace(/\.ts$/, '').toLowerCase());
    const clashes = files.filter((_, at) => specifiers.indexOf(specifiers[at]!) !== at);
    expect(clashes).toEqual([]);
  });
});
