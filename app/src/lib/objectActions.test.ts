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
      'rename',
      'dependencies',
      'privileges',
      'maintenance',
      'drop',
    ]);
  });
  it('lets every kind be duplicated, renamed and dropped', () => {
    expect(ids('view')).toEqual([
      'ddl',
      'duplicate',
      'rename',
      'dependencies',
      'privileges',
      'drop',
    ]);
    expect(ids('sequence')).toEqual(['ddl', 'duplicate', 'rename', 'privileges', 'drop']);
    expect(ids('foreign_table')).toEqual(['duplicate', 'rename', 'drop']);
  });
  it('blocks every change on read-only connections', () => {
    const blocked = actionsFor('table', true).filter((a) => a.blockedByReadOnly);
    expect(blocked.map((a) => a.id)).toEqual([
      'import',
      'duplicate',
      'rename',
      'maintenance',
      'drop',
    ]);
  });
});
