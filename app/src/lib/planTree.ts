export type PlanMode = 'explain' | 'analyze';

export interface PlanNode {
  label: string;
  totalCost: number;
  /** This node's share of the root's total cost, 0..1; drives the highlight bar. */
  costShare: number;
  estimatedRows: number;
  actualRows: number | null;
  actualMs: number | null;
  loops: number | null;
  children: PlanNode[];
}

export interface Plan {
  root: PlanNode;
  planningMs: number | null;
  executionMs: number | null;
}

type RawNode = Record<string, unknown>;

/** `EXPLAIN` text for a statement; ANALYZE actually executes it, so callers must confirm first. */
export function explainSql(sql: string, mode: PlanMode): string {
  const body = sql.trim().replace(/;+\s*$/, '');
  const options = mode === 'analyze' ? 'ANALYZE, BUFFERS, FORMAT JSON' : 'FORMAT JSON';
  return `EXPLAIN (${options}) ${body}`;
}

const asNumber = (value: unknown): number | null => (typeof value === 'number' ? value : null);

function describe(raw: RawNode): string {
  const kind = String(raw['Node Type'] ?? 'Unknown');
  const relation = raw['Relation Name'];
  if (typeof relation !== 'string') return kind;
  const alias = raw['Alias'];
  return alias && alias !== relation ? `${kind} on ${relation} ${alias}` : `${kind} on ${relation}`;
}

function toNode(raw: RawNode, rootCost: number): PlanNode {
  const totalCost = asNumber(raw['Total Cost']) ?? 0;
  const children = Array.isArray(raw['Plans']) ? (raw['Plans'] as RawNode[]) : [];
  return {
    label: describe(raw),
    totalCost,
    costShare: rootCost > 0 ? Math.min(1, totalCost / rootCost) : 0,
    estimatedRows: asNumber(raw['Plan Rows']) ?? 0,
    actualRows: asNumber(raw['Actual Rows']),
    actualMs: asNumber(raw['Actual Total Time']),
    loops: asNumber(raw['Actual Loops']),
    children: children.map((child) => toNode(child, rootCost)),
  };
}

/** Parses the single-cell JSON that `EXPLAIN (FORMAT JSON)` returns. Throws naming the bad input. */
export function parsePlan(json: string | null): Plan {
  const parsed: unknown = json === null ? null : JSON.parse(json);
  const entry = Array.isArray(parsed) ? (parsed[0] as RawNode | undefined) : undefined;
  const rawRoot = entry?.['Plan'] as RawNode | undefined;
  if (!rawRoot) {
    throw new Error(
      `Not an EXPLAIN (FORMAT JSON) result; expected [{"Plan": ...}], got ${json?.slice(0, 60)}`,
    );
  }
  return {
    root: toNode(rawRoot, asNumber(rawRoot['Total Cost']) ?? 0),
    planningMs: asNumber(entry?.['Planning Time']),
    executionMs: asNumber(entry?.['Execution Time']),
  };
}
