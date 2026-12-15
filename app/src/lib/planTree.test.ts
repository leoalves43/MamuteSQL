import { describe, expect, it } from 'vitest';
import { explainSql, parsePlan } from './planTree';

const sample = JSON.stringify([
  {
    Plan: {
      'Node Type': 'Hash Join',
      'Total Cost': 100,
      'Plan Rows': 10,
      'Actual Rows': 8,
      'Actual Total Time': 3.5,
      'Actual Loops': 1,
      Plans: [
        {
          'Node Type': 'Seq Scan',
          'Relation Name': 'users',
          Alias: 'u',
          'Total Cost': 75,
          'Plan Rows': 5,
        },
        {
          'Node Type': 'Seq Scan',
          'Relation Name': 'orders',
          Alias: 'orders',
          'Total Cost': 20,
          'Plan Rows': 5,
        },
      ],
    },
    'Planning Time': 0.2,
    'Execution Time': 4.1,
  },
]);

describe('explainSql', () => {
  it('wraps the statement and drops the trailing semicolon', () => {
    expect(explainSql('select 1;', 'explain')).toBe('EXPLAIN (FORMAT JSON) select 1');
  });
  it('adds ANALYZE and BUFFERS for analyze mode', () => {
    expect(explainSql(' select 1 ', 'analyze')).toBe(
      'EXPLAIN (ANALYZE, BUFFERS, FORMAT JSON) select 1',
    );
  });
});

describe('parsePlan', () => {
  it('builds the tree with labels, cost shares and timings', () => {
    const plan = parsePlan(sample);
    expect(plan.root.label).toBe('Hash Join');
    expect(plan.root.actualRows).toBe(8);
    expect(plan.root.children.map((c) => c.label)).toEqual([
      'Seq Scan on users u',
      'Seq Scan on orders',
    ]);
    expect(plan.root.children[0]?.costShare).toBe(0.75);
    expect(plan.planningMs).toBe(0.2);
    expect(plan.executionMs).toBe(4.1);
  });
  it('leaves actuals null for a plain EXPLAIN', () => {
    const plan = parsePlan(sample);
    expect(plan.root.children[0]?.actualMs).toBeNull();
  });
  it('rejects non-plan input with the offending value', () => {
    expect(() => parsePlan('[1]')).toThrow('got [1]');
    expect(() => parsePlan(null)).toThrow('Not an EXPLAIN');
  });
});
