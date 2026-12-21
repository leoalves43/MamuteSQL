import { describe, expect, it } from 'vitest';
import { UnsavedChanges, type Discardable } from './unsavedChanges.svelte';

class FakeChanges implements Discardable {
  constructor(public count: number) {}
  discard() {
    this.count = 0;
  }
}

describe('UnsavedChanges', () => {
  it('does not ask when the tabs have nothing to lose', async () => {
    const unsaved = new UnsavedChanges();
    unsaved.register('a', new FakeChanges(0));
    unsaved.register('b', new FakeChanges(2));
    expect(await unsaved.confirm(['a', 'missing'])).toBe(true);
    expect(unsaved.question).toBeNull();
  });

  it('keeps the changes on cancel and discards them on accept', async () => {
    const unsaved = new UnsavedChanges();
    const first = new FakeChanges(1);
    const second = new FakeChanges(2);
    unsaved.register('a', first);
    unsaved.register('b', second);
    const refused = unsaved.confirm();
    expect(unsaved.question?.count).toBe(3);
    expect(await unsaved.confirm(['a'])).toBe(false);
    unsaved.question?.answer(false);
    expect([await refused, first.count, second.count]).toEqual([false, 1, 2]);
    const accepted = unsaved.confirm(['b']);
    unsaved.question?.answer(true);
    expect([await accepted, first.count, second.count]).toEqual([true, 1, 0]);
  });

  it('forgets a tab that unregisters', async () => {
    const unsaved = new UnsavedChanges();
    const forget = unsaved.register('a', new FakeChanges(1));
    forget();
    expect(await unsaved.confirm()).toBe(true);
  });
});
