import { describe, expect, it } from 'vitest';
import { describeFinding } from './risks';

describe('describeFinding', () => {
  it('names the statement number and the consequence', () => {
    expect(describeFinding({ statement: 2, risk: { kind: 'delete_without_where' } })).toBe(
      'Statement 2: DELETE without WHERE removes every row of the table.',
    );
    expect(describeFinding({ statement: 1, risk: { kind: 'update_without_where' } })).toContain(
      'every row',
    );
    expect(describeFinding({ statement: 4, risk: { kind: 'truncate' } })).toContain('TRUNCATE');
  });

  it('shows the dropped object type in capitals', () => {
    const text = describeFinding({
      statement: 3,
      risk: { kind: 'drop', object: 'materialized view' },
    });
    expect(text).toContain('DROP MATERIALIZED VIEW');
  });
});
