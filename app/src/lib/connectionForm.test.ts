import { describe, expect, it } from 'vitest';
import {
  buildServer,
  databaseLabel,
  emptyForm,
  formFromServer,
  mergeDiscovered,
  serverLabel,
  validateForm,
} from './connectionForm';

const filled = () => {
  const form = emptyForm('id-1');
  Object.assign(form, { host: ' 10.0.0.5 ', user: 'leo', alias: ' Producao ' });
  form.databases = [
    { name: 'geo', selected: true, alias: 'Geo' },
    { name: 'other', selected: false, alias: '' },
  ];
  return form;
};

describe('validateForm', () => {
  it('accepts a complete form', () => expect(validateForm(filled())).toEqual([]));

  it('names the offending port value and the expected range', () => {
    const form = filled();
    form.port = 'abc';
    expect(validateForm(form)[0]).toContain('"abc"');
    form.port = '70000';
    expect(validateForm(form)[0]).toContain('1 to 65535');
  });

  it('requires host, user and at least one ticked database', () => {
    expect(validateForm(emptyForm('x'))).toHaveLength(3);
  });
});

describe('buildServer', () => {
  it('trims text, drops blank aliases and keeps only ticked databases', () => {
    const server = buildServer(filled());
    expect(server).toMatchObject({ host: '10.0.0.5', alias: 'Producao', port: 5432 });
    expect(server.databases).toEqual([{ name: 'geo', alias: 'Geo', schemas: [] }]);
  });

  it('round-trips through formFromServer', () => {
    const server = buildServer(filled());
    expect(buildServer(formFromServer(server))).toEqual(server);
  });
});

describe('labels', () => {
  it('prefer alias over host/name so nobody memorises IPs', () => {
    expect(serverLabel({ alias: 'Producao', host: '10.0.0.5' })).toBe('Producao');
    expect(serverLabel({ host: '10.0.0.5' })).toBe('10.0.0.5');
    expect(serverLabel({ alias: '  ', host: 'h' })).toBe('h');
    expect(databaseLabel({ name: 'geo', alias: 'Geo' })).toBe('Geo');
  });
});

describe('mergeDiscovered', () => {
  it('keeps earlier ticks and aliases and appends new databases unticked', () => {
    const merged = mergeDiscovered(filled().databases, ['geo', 'fresh']);
    expect(merged).toEqual([
      { name: 'geo', selected: true, alias: 'Geo' },
      { name: 'fresh', selected: false, alias: '' },
    ]);
  });
});
