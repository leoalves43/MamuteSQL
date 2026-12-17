import { describe, expect, it } from 'vitest';
import { actionsFor } from './objectActions';

const ids = (kind: Parameters<typeof actionsFor>[0], readOnly = false) =>
  actionsFor(kind, readOnly).map((action) => action.id);

describe('actionsFor', () => {
  it('offers the full set for tables', () => {
    expect(ids('table')).toEqual([
      'ddl',
      'import',
      'edit',
      'duplicate',
      'dependencies',
      'privileges',
      'maintenance',
    ]);
  });
  it('trims the set per kind', () => {
    expect(ids('view')).toEqual(['ddl', 'dependencies', 'privileges']);
    expect(ids('materialized_view')).toEqual(['ddl', 'dependencies', 'maintenance']);
    expect(ids('sequence')).toEqual(['ddl', 'privileges']);
  });
  it('blocks import and maintenance, and only them, on read-only connections', () => {
    const blocked = actionsFor('table', true).filter((a) => a.blockedByReadOnly);
    expect(blocked.map((a) => a.id)).toEqual(['import', 'maintenance']);
  });
});
