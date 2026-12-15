import { describe, expect, it } from 'vitest';
import { buildViews } from './cellViews';

const hexOf = (text: string) =>
  '\\x' + [...new TextEncoder().encode(text)].map((b) => b.toString(16).padStart(2, '0')).join('');

describe('buildViews', () => {
  it('offers JSON first for json text, with text as the fallback view', () => {
    const views = buildViews('{"a":1}');
    expect(views.modes).toEqual(['json', 'text']);
    expect(views.json).toContain('"a": 1');
  });
  it('plain text only offers text', () => {
    expect(buildViews('hello').modes).toEqual(['text']);
  });
  it('bytea holding text decodes to text and adds hex last', () => {
    const views = buildViews(hexOf('<a><b/></a>'));
    expect(views.modes).toEqual(['xml', 'text', 'hex']);
    expect(views.byteCount).toBe(11);
  });
  it('a png becomes an inline image data url and image comes first', () => {
    const views = buildViews('\\x89504e470d0a1a0a');
    expect(views.modes).toEqual(['image', 'hex']);
    expect(views.imageUrl).toMatch(/^data:image\/png;base64,/);
  });
  it('binary that is not an image only offers hex', () => {
    const views = buildViews('\\x000102');
    expect(views.modes).toEqual(['hex']);
    expect(views.kind).toBe('binary');
    expect(views.imageUrl).toBeNull();
  });
});
