import { describe, expect, it } from 'vitest';
import { detectLocale, translate } from './translate';
import { en } from './en';
import { ptBR } from './pt-BR';

describe('translate', () => {
  it('fills placeholders and leaves unknown ones visible', () => {
    expect(translate({ a: 'x {n} y {m}' }, 'a', { n: 3 })).toBe('x 3 y {m}');
  });
  it('returns the key for a missing entry so gaps show on screen', () => {
    expect(translate({}, 'nope')).toBe('nope');
  });
});

describe('detectLocale', () => {
  it('prefers a stored choice, then the browser language, then English', () => {
    expect(detectLocale('en', 'pt-BR')).toBe('en');
    expect(detectLocale(null, 'pt-PT')).toBe('pt-BR');
    expect(detectLocale('klingon', 'fr')).toBe('en');
    expect(detectLocale(null, undefined)).toBe('en');
  });
});

describe('dictionaries', () => {
  const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();
  it('Portuguese has exactly the English keys', () => {
    expect(Object.keys(ptBR).sort()).toEqual(Object.keys(en).sort());
  });
  it('every entry uses the same placeholders in both languages', () => {
    for (const key of Object.keys(en) as (keyof typeof en)[]) {
      expect(placeholders(ptBR[key]), key).toEqual(placeholders(en[key]));
    }
  });
});

describe('language switch', () => {
  it('changes what t() returns, and back', async () => {
    const { language, t } = await import('./index.svelte');
    expect(t('common.cancel')).toBe('Cancel');
    language.set('pt-BR');
    expect(t('common.cancel')).toBe('Cancelar');
    language.set('en');
  });
});
