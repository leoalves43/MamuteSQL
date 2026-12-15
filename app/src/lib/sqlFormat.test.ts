import { describe, expect, it } from 'vitest';
import { formatSql } from './sqlFormat';

describe('formatSql', () => {
  it('uppercases keywords and breaks clauses onto lines', () => {
    expect(formatSql('select a from t where a=1', ':')).toBe(
      'SELECT\n  a\nFROM\n  t\nWHERE\n  a = 1',
    );
  });
  it('keeps :param and :: casts intact', () => {
    const out = formatSql("select :id, '{}'::jsonb", ':');
    expect(out).toContain(':id');
    expect(out).toContain("'{}'::jsonb");
  });
  it('honours a custom prefix', () => {
    expect(formatSql('select @id', '@')).toContain('@id');
  });
  it('returns the input untouched when it cannot be formatted', () => {
    expect(formatSql("select 'unterminated", ':')).toBe("select 'unterminated");
  });
});
