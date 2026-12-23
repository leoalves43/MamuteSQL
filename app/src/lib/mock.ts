// In-memory stand-in for the Rust side so the UI can be developed and tested in a plain browser.
import type { Api } from './api';
import { mockTransfer } from './backupApi';
import { startDemoMonitor } from './monitorMock';
import { DEMO_COPY_TABLES, demoCopyPreview, demoCopyRun } from './copyMock';
import { demoServerConfig } from './serverConfigMock';
import { DEMO_DIFFERENCES, DEMO_ER, demoScript } from './compareMock';
import type {
  AiProviderInfo,
  AiReply,
  CatalogObject,
  ObjectRequest,
  TriggerChange,
  DependencyNode,
  BackendActivity,
  PreparedTransaction,
  PrivilegeGrant,
  RoleDef,
  MetadataHit,
  StatementSpan,
  TableDef,
  ExportSummary,
  Finding,
  ParamValue,
  Script,
  ProbeRequest,
  ProbeResult,
  QueryOutcome,
  ResultFilter,
  ServerEntry,
  TableColumns,
} from './types';

/** `?demo` in the URL seeds one server so every dialog can be opened in a plain browser. */
const demoServer = {
  id: 'demo',
  alias: 'Demo',
  host: 'localhost',
  port: 5432,
  user: 'demo',
  ssl_mode: 'prefer',
  environment: 'dev',
  read_only: false,
  databases: [{ name: 'geo', schemas: ['public'] }],
} as unknown as ServerEntry;
const servers: ServerEntry[] = location.search.includes('demo') ? [demoServer] : [];

const BIG_ROWS = 100_000;
const mockTables: TableColumns[] = [
  { schema: 'public', name: 'people', columns: ['id', 'name', 'born_at'] },
  { schema: 'public', name: 'orders', columns: ['id', 'person_id', 'total'] },
  { schema: 'geo', name: 'parcels', columns: ['gid', 'area', 'owner_id'] },
];
let mockPath = ['"$user"', 'public'].map((entry) => entry.replaceAll('"', ''));

// Mirrors the Rust parser closely enough for the UI: skips `::` casts.
function mockParams(sql: string): string[] {
  const names = [...sql.matchAll(/(?<!:):([A-Za-z_]\w*)/g)].map((match) => match[1] ?? '');
  return [...new Set(names)];
}

/** One EXPLAIN (FORMAT JSON) cell, as Postgres sends it: a nested hash join over two scans. */
function mockPlanOutcome(): QueryOutcome {
  const scan = (relation: string, rows: number, cost: number) => ({
    'Node Type': 'Seq Scan',
    'Relation Name': relation,
    'Total Cost': cost,
    'Plan Rows': rows,
  });
  const plan = [
    {
      Plan: {
        'Node Type': 'Hash Join',
        'Total Cost': 48.5,
        'Plan Rows': 120,
        Plans: [scan('orders', 120, 20.1), scan('people', 40, 12.3)],
      },
    },
  ];
  return {
    sets: [
      {
        columns: ['QUERY PLAN'],
        rows: [[JSON.stringify(plan)]],
        rows_affected: 1,
        truncated: false,
      },
    ],
    elapsed_ms: 2,
  };
}

/** A 1x1 PNG, a JSON document, XML and raw bytes: one row each, for the cell viewer. */
function mockBlobOutcome(): QueryOutcome {
  const png =
    '\\x89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d4944415478da63fcffff3f0300050001a5f645400000000049454e44ae426082';
  const rows = [
    ['1', png],
    ['2', '{"a":1,"b":[true,null]}'],
    ['3', '<a><b>x</b></a>'],
    ['4', '\\x000102ff'],
  ];
  return {
    sets: [{ columns: ['id', 'payload'], rows, rows_affected: 4, truncated: false }],
    elapsed_ms: 3,
  };
}

function mockOutcome(sql: string, values: Record<string, ParamValue>): QueryOutcome {
  if (/fail/i.test(sql)) throw 'ERROR: relation "fail" does not exist (mock)';
  if (/blob/i.test(sql)) return mockBlobOutcome();
  if (/^\s*explain/i.test(sql)) return mockPlanOutcome();
  const count = /big/i.test(sql) ? BIG_ROWS : 3;
  const rows = Array.from({ length: count }, (_, i) => [
    String(i + 1),
    i % 2 ? null : `row ${i + 1}`,
  ]);
  const shown = Object.keys(values).length ? ` with ${JSON.stringify(values)}` : '';
  // Mirrors the backend's refusal (spec 003, AC27) for the commands a browser demo can try.
  const filter_refusal = /^\s*show\b/i.test(sql)
    ? 'only SELECT, WITH, VALUES and TABLE can be filtered, got "show" (mock)'
    : null;
  return {
    filter_refusal,
    sets: [{ columns: ['id', `name${shown}`], rows, rows_affected: count, truncated: false }],
    elapsed_ms: 12,
  };
}

// Stand-in for the server-side filter: honours ticked values; a condition with "fail" errors.
function mockFiltered(outcome: QueryOutcome, filter: ResultFilter): QueryOutcome {
  if (/fail/i.test(filter.condition)) throw 'ERROR: column "fail" does not exist (mock)';
  const sets = outcome.sets.map((set) => ({
    ...set,
    rows: set.rows.filter((row) =>
      filter.columns.every((column) => {
        if (column.kind !== 'values') return true;
        const cell = row[set.columns.indexOf(column.column)] ?? null;
        return cell === null ? column.include_null : column.values.includes(cell);
      }),
    ),
  }));
  return { ...outcome, sets };
}

let demoMonitorTimer: ReturnType<typeof setInterval> | undefined;
const stopDemoMonitor = () => clearInterval(demoMonitorTimer);

export const mockApi: Api = {
  transfer: mockTransfer,
  serverConfig: demoServerConfig(),
  async tableComment() {
    return 'Demo table: one row per order.';
  },
  async columnChangeScript(_sessionId, schema, table, change) {
    const target = `ALTER TABLE "${schema}"."${table}"`;
    if (change.action === 'drop') {
      return { sql: `${target} DROP COLUMN "${change.original}";\n`, notes: [] };
    }
    const { name, type_name } = change.column;
    const sql =
      change.action === 'add'
        ? `${target} ADD COLUMN "${name}" ${type_name};\n`
        : name === change.original
          ? ''
          : `${target} RENAME COLUMN "${change.original}" TO "${name}";\n`;
    return { sql, notes: [] };
  },
  async columnDependents(_sessionId, _schema, table, column) {
    return column === 'id' ? [{ name: `${table}_pkey`, definition: 'PRIMARY KEY (id)' }] : [];
  },
  async applyColumnChange() {},
  async erDiagram(_serverId, _database, schema, views) {
    const demo = structuredClone(DEMO_ER);
    if (views) demo.tables.push({ name: 'open_orders', kind: 'view', columns: [] });
    return { ...demo, schema };
  },
  async compareSchemaNames() {
    return ['public', 'stage'];
  },
  async compareSchemas() {
    return structuredClone(DEMO_DIFFERENCES);
  },
  async compareScript(_target, chosen) {
    return demoScript(chosen);
  },
  async copyTableNames() {
    return [...DEMO_COPY_TABLES];
  },
  async copyPreview(request) {
    return demoCopyPreview(request);
  },
  async copyRun(_copyId, request, _confirm, onProgress) {
    return demoCopyRun(request, onProgress);
  },
  async copyCancel() {},
  async monitorStart(onEntry) {
    stopDemoMonitor();
    demoMonitorTimer = startDemoMonitor(onEntry);
  },
  async monitorStop() {
    stopDemoMonitor();
  },
  async tableLinks(_serverId, _database, schema, table) {
    const child = (name: string, other: string) => ({
      name,
      direction: 'incoming' as const,
      child_schema: schema,
      child_table: other,
      child_columns: ['order_id'],
      parent_schema: schema,
      parent_table: table,
      parent_columns: ['id'],
    });
    const parent = {
      name: 'customer_fk',
      direction: 'outgoing' as const,
      child_schema: schema,
      child_table: table,
      child_columns: ['name'],
      parent_schema: schema,
      parent_table: 'customers',
      parent_columns: ['name'],
    };
    return [child('lines_fk', 'lines'), child('audit_fk', 'audit'), parent];
  },
  async detailCondition(columns, values, nullsMatch) {
    if (!nullsMatch && values.includes(null)) return null;
    return columns.map((column, at) => `${column} = ${values[at]}`).join(' AND ');
  },
  async detailCountSql(schema, table, condition) {
    return `select count(*) from ${schema}.${table} where ${condition}`;
  },
  async listServers(): Promise<ServerEntry[]> {
    return structuredClone(servers);
  },
  async saveServer(server: ServerEntry): Promise<void> {
    const at = servers.findIndex((s) => s.id === server.id);
    if (at >= 0) servers[at] = structuredClone(server);
    else servers.push(structuredClone(server));
  },
  async deleteServer(id: string): Promise<void> {
    const at = servers.findIndex((s) => s.id === id);
    if (at >= 0) servers.splice(at, 1);
  },
  async probeServer(request: ProbeRequest): Promise<ProbeResult> {
    if (request.host === 'fail') throw 'connect failed: connection refused (mock)';
    return { version: '9.6.22', databases: ['postgres', 'geosiap', 'reports'] };
  },
  async openSession(): Promise<string> {
    return `mock-session-${Math.random().toString(36).slice(2)}`;
  },
  async closeSession(): Promise<void> {},
  async queryParams(sql: string): Promise<string[]> {
    return mockParams(sql);
  },
  async runQuery(_sessionId, sql, _prefix, values, filter): Promise<QueryOutcome> {
    // Stand-ins for a slow query and for a statement that returns no rows.
    if (/pg_sleep/i.test(sql)) await new Promise((done) => setTimeout(done, 8000));
    if (/^\s*update\b/i.test(sql)) {
      const set = { columns: [], rows: [], rows_affected: 3, truncated: false };
      return { sets: [set], elapsed_ms: 4 };
    }
    const outcome = mockOutcome(sql, values);
    return filter ? mockFiltered(outcome, filter) : outcome;
  },
  async cancelQuery(): Promise<void> {},
  async listSchemas(): Promise<string[]> {
    return ['geo', 'public'];
  },
  async getSearchPath(): Promise<string[]> {
    return [...mockPath];
  },
  async setSearchPath(_sessionId, schemas): Promise<void> {
    mockPath = [...schemas];
  },
  async listColumns(_sessionId, schemas): Promise<TableColumns[]> {
    return mockTables.filter((table) => schemas.includes(table.schema));
  },
  async checkSql(sql: string): Promise<Finding[]> {
    // Crude stand-in for the Rust detector, enough to exercise the dialog in a browser.
    return /^\s*delete\s+from\s+\w+\s*;?\s*$/i.test(sql)
      ? [{ statement: 1, risk: { kind: 'delete_without_where' } }]
      : [];
  },
  async exportQuery(_sessionId, _sql, _prefix, _values, _format, path): Promise<ExportSummary> {
    return { rows: BIG_ROWS, path };
  },
  async writeSettingsFile(): Promise<void> {},
  async onCloseRequested() {},
  update: {
    check: async () => ({
      version: '9.0.0',
      notes: 'Demo release notes.',
      canInstall: true,
      url: 'https://github.com/leoalves43/MamuteSQL/releases',
    }),
    install: async (onProgress) => {
      onProgress(0.4);
      throw new Error('demo mode installs nothing');
    },
  },
  async editInfo() {
    return {
      schema: 'geo',
      table: 'lotes',
      columns: [
        { name: 'id', editable: false, key: true, insertable: true },
        { name: 'name', editable: true, key: false, insertable: true },
      ],
      indexed_key: true,
      refusal: null,
    };
  },
  async previewEdits(edits) {
    return [
      ...edits.deletes.map(
        (row) => `delete from "geo"."lotes" where "id" = '${row.key[0]?.value}'`,
      ),
      ...edits.rows.map((row) => `update "geo"."lotes" set "name" = '${row.changes[0]?.new}'`),
      ...edits.inserts.map((values) => `insert into "geo"."lotes" -- ${values.length}`),
    ];
  },
  async saveEdits() {},
  async tableFields() {
    const field = { nullable: true, default: null, key_position: null, comment: null };
    return [
      { ...field, name: 'id', type_name: 'integer', nullable: false, key_position: 1 },
      { ...field, name: 'name', type_name: 'text', comment: 'demo' },
    ];
  },
  async tableDataSql(schema, table) {
    const all = `select * from ${schema}.${table}`;
    return { shown: `${all} limit 1001`, all };
  },
  async pickImportPath() {
    return '/tmp/pessoas.csv';
  },
  async importPreview(request) {
    const columns = [
      { name: 'id', type_name: 'integer', required: true },
      { name: 'nome', type_name: 'text', required: false },
    ];
    const mapping = request.mapping ?? ['id', 'nome'];
    return {
      sheets: [],
      delimiter: request.delimiter ?? ';',
      encoding: request.encoding ?? 'utf8',
      columns,
      headers: ['id', 'nome'],
      mapping,
      targets: mapping.filter((name): name is string => name !== null),
      rows: [['1', 'ana'].filter((_, i) => mapping[i]), ['2', 'joão'].filter((_, i) => mapping[i])],
      total_rows: 2,
      problems: mapping[0] === 'id' ? [] : ['required column id is not mapped'],
    };
  },
  async importRun() {
    return 2;
  },
  async importCancel() {},
  async pickSavePath(defaultName): Promise<string | null> {
    return `/tmp/${defaultName}`;
  },
  async listObjects(_sessionId, schema): Promise<CatalogObject[]> {
    return [
      { schema, name: 'orders', kind: 'table' },
      { schema, name: 'people', kind: 'table' },
      { schema, name: 'v_orders', kind: 'view' },
      { schema, name: 'sq', kind: 'sequence' },
      { schema, name: 'posint', kind: 'domain' },
      { schema, name: 'mood', kind: 'enum_type' },
    ];
  },
  async objectDdl(_sessionId, schema, name): Promise<Script> {
    return { sql: `-- mock DDL\nCREATE TABLE "${schema}"."${name}" (id integer);\n`, notes: [] };
  },
  async tableTriggers(_sessionId, schema, name) {
    const definition = `CREATE TRIGGER audit AFTER UPDATE ON ${schema}.${name} FOR EACH ROW EXECUTE PROCEDURE public.audit()`;
    const timing = 'AFTER (row)';
    return [
      {
        name: 'audit',
        definition,
        timing,
        events: 'UPDATE',
        function: 'public.audit',
        enabled: true,
      },
    ];
  },
  async triggerChangeScript(schema, table, change: TriggerChange) {
    if (change.action === 'create' || change.action === 'replace') return `${change.sql}\n`;
    return `-- ${change.action} ${change.name} on ${schema}.${table}\n`;
  },
  async applyTriggerChange() {},
  async objectSignatures() {
    return ['a integer', 'a text'];
  },
  async objectChangeScript(_sessionId, request: ObjectRequest): Promise<Script> {
    const target = `"${request.schema}"."${request.name}"`;
    const { change } = request;
    if (change.action === 'rename') {
      return { sql: `ALTER TABLE ${target} RENAME TO "${change.new_name}";\n`, notes: [] };
    }
    if (change.action === 'drop') {
      return { sql: `DROP TABLE ${target}${change.cascade ? ' CASCADE' : ''};\n`, notes: [] };
    }
    return { sql: `CREATE TABLE "${change.new_name}" (LIKE ${target});\n`, notes: [] };
  },
  async dropDependents(_serverId, _database, request: ObjectRequest) {
    return request.name === 'orders' ? 'view public.v_orders depends on table public.orders' : null;
  },
  async applyObjectChange() {},
  async listActivity(): Promise<BackendActivity[]> {
    const base = { user: 'app', database: 'geo', application: 'psql', client: '10.0.0.5' };
    return [
      {
        pid: 101,
        state: 'active',
        wait: null,
        query: 'select 1',
        query_seconds: 0.2,
        blocked_by: [],
        ...base,
      },
      {
        pid: 102,
        state: 'active',
        wait: 'Lock:relation',
        query: 'update t set a = 1',
        query_seconds: 31,
        blocked_by: [101],
        ...base,
      },
    ];
  },
  async listPreparedTransactions(): Promise<PreparedTransaction[]> {
    return [{ gid: 'tx-1', owner: 'app', database: 'geo', prepared_at: '2026-01-01 10:00:00+00' }];
  },
  async signalBackend(): Promise<boolean> {
    return true;
  },
  async preparedScript(gid, commit): Promise<Script> {
    return { sql: `${commit ? 'COMMIT' : 'ROLLBACK'} PREPARED '${gid}';\n`, notes: [] };
  },
  async listRoles(): Promise<RoleDef[]> {
    const base = { superuser: false, create_db: false, create_role: false };
    return [
      { name: 'app_rw', can_login: true, member_of: ['app_group'], ...base },
      { name: 'app_group', can_login: false, member_of: [], ...base },
    ];
  },
  async objectPrivileges(): Promise<PrivilegeGrant[]> {
    return [{ grantee: 'app_rw', privilege: 'SELECT', grantable: false }];
  },
  async roleScript(operation): Promise<Script> {
    return { sql: `-- mock role ${operation.op};\n`, notes: [] };
  },
  async grantScript(request): Promise<Script> {
    return { sql: `-- mock grant ${request.name};\n`, notes: [] };
  },
  async maintenanceScript(action, schema, name): Promise<Script> {
    return { sql: `-- mock ${action.kind} ${schema}.${name};\n`, notes: [] };
  },
  async dependencyTree(_sessionId, schema, _name, direction): Promise<DependencyNode[]> {
    const view = (name: string, depth: number): DependencyNode => ({
      schema,
      name,
      kind: 'view',
      depth,
    });
    return direction === 'used_by' ? [view('v_orders', 1), view('v_report', 2)] : [];
  },
  async searchMetadata(_sessionId, text): Promise<MetadataHit[]> {
    const all: MetadataHit[] = [
      { schema: 'public', name: 'orders', kind: 'table', column: null },
      { schema: 'public', name: 'orders', kind: 'table', column: 'order_date' },
      { schema: 'public', name: 'find_orders', kind: 'function', column: null },
    ];
    const needle = text.toLowerCase();
    return all.filter((hit) => (hit.column ?? hit.name).toLowerCase().includes(needle));
  },
  async splitScript(sql): Promise<StatementSpan[]> {
    // Naive: good enough for the browser mock; the real splitter is in Rust.
    let from = 0;
    return sql
      .split(';')
      .map((piece) => {
        const at = from;
        from += piece.length + 1;
        return { from: at, to: at + piece.length, text: piece.trim() };
      })
      .filter((span) => span.text);
  },
  async tableDefinition(_sessionId, schema, name): Promise<TableDef> {
    const column = (n: string, type_name: string) => ({
      name: n,
      type_name,
      not_null: n === 'id',
      default: null,
      identity: null,
      generated: null,
    });
    return {
      schema,
      name,
      columns: [column('id', 'integer'), column('name', 'text')],
      constraints: [
        { name: `${name}_pkey`, definition: 'PRIMARY KEY (id)', is_foreign_key: false },
      ],
      indexes: [],
    };
  },
  async alterTableScript(_sessionId, schema, name): Promise<Script> {
    return {
      sql: `ALTER TABLE "${schema}"."${name}" ADD COLUMN mock integer;\n`,
      notes: ['Mock script.'],
    };
  },
  async aiProviders(): Promise<AiProviderInfo[]> {
    return [
      { id: 'claude-code', label: 'Claude Code', available: true },
      { id: 'codex', label: 'OpenAI Codex', available: false },
    ];
  },
  async aiAsk(_sessionId, request): Promise<AiReply> {
    const sql = 'select * from geo.people limit 10;';
    return { text: `Mock answer to "${request.task}":\n\`\`\`sql\n${sql}\n\`\`\``, sql };
  },
};
