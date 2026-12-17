import { afterEach, describe, expect, it, vi } from 'vitest';
import { floatBy, onBody } from './floating';

class FakeElement {
  offsetWidth = 240;
  offsetHeight = 180;
  style = { left: '', top: '' };
  children: FakeElement[] = [];
  removed = false;
  appendChild(child: FakeElement) {
    this.children.push(child);
  }
  remove() {
    this.removed = true;
  }
}

const element = (fake: FakeElement) => fake as unknown as HTMLElement;
const anchor = (top: number) => ({ left: 1300, right: 1315, top, bottom: top + 20 }) as DOMRect;

describe('popups that leave the grid header', () => {
  const body = new FakeElement();
  vi.stubGlobal('document', { body });
  vi.stubGlobal('window', { innerWidth: 1366, innerHeight: 730 });
  afterEach(() => (body.children = []));

  it('moves the node to the body and removes it on destroy', () => {
    const node = new FakeElement();
    const mounted = onBody(element(node), element(body));
    expect(body.children).toEqual([node]);
    mounted.destroy();
    expect(node.removed).toBe(true);
  });

  it('opens below the anchor, kept inside the window', () => {
    const node = new FakeElement();
    floatBy(element(node), anchor(200));
    expect(node.style).toEqual({ left: '1126px', top: '220px' });
  });

  it('opens above, touching the anchor, when there is no room below', () => {
    const node = new FakeElement();
    floatBy(element(node), anchor(600));
    expect(node.style.top).toBe('420px');
  });
});
