// Mirrors the serde types in mamutesql-core (connection.rs) and the Tauri commands.
export type SslMode = 'disable' | 'prefer' | 'require';
export type Environment = 'dev' | 'staging' | 'prod';

export interface DatabaseEntry {
  name: string;
  alias?: string;
  schemas: string[];
}

export interface SshTunnel {
  host: string;
  port: number;
  user: string;
  key_path?: string;
}

export interface ServerEntry {
  id: string;
  alias?: string;
  host: string;
  port: number;
  user: string;
  ssl_mode: SslMode;
  environment: Environment;
  read_only: boolean;
  databases: DatabaseEntry[];
  ssh?: SshTunnel;
}

export interface ProbeRequest {
  server_id?: string;
  host: string;
  port: number;
  user: string;
  ssl_mode: SslMode;
  password?: string;
  database?: string;
  ssh?: SshTunnel;
}

export interface ProbeResult {
  version: string;
  databases: string[];
}

export type ParamValue =
  { kind: 'text'; value: string } | { kind: 'raw'; value: string } | { kind: 'null' };

export interface ResultSet {
  columns: string[];
  rows: (string | null)[][];
  rows_affected: number;
  truncated: boolean;
}

export interface QueryOutcome {
  sets: ResultSet[];
  elapsed_ms: number;
  /** Why this result cannot be filtered; null or absent when it can. */
  filter_refusal?: string | null;
}

export const FILTER_OPERATORS = ['=', '<>', '<', '<=', '>', '>=', 'like', 'ilike'] as const;
export type FilterOperator = (typeof FILTER_OPERATORS)[number];
export interface Comparison {
  operator: FilterOperator;
  value: string;
}
export type ColumnFilter = { column: string } & (
  | { kind: 'values'; values: string[]; include_null: boolean }
  | { kind: 'custom'; first: Comparison; second: ['and' | 'or', Comparison] | null }
);
/** Mirrors `ResultFilter` in core: the condition box plus the column funnels, joined with AND. */
export interface ResultFilter {
  condition: string;
  columns: ColumnFilter[];
}

export interface TableColumns {
  schema: string;
  name: string;
  columns: string[];
}

export type Risk =
  | { kind: 'delete_without_where' }
  | { kind: 'update_without_where' }
  | { kind: 'drop'; object: string }
  | { kind: 'truncate' };

export interface Finding {
  statement: number;
  risk: Risk;
}

export type ExportFormat =
  | { kind: 'xlsx' }
  | { kind: 'csv'; delimiter: string; bom: boolean }
  | { kind: 'json' }
  | { kind: 'sql'; table: string }
  | { kind: 'html' }
  | { kind: 'xml' }
  | { kind: 'pdf' };

export interface ExportSummary {
  rows: number;
  path: string;
}

export type ObjectKind =
  | 'table'
  | 'view'
  | 'materialized_view'
  | 'sequence'
  | 'foreign_table'
  | 'function'
  | 'procedure'
  | 'domain'
  | 'enum_type'
  | 'composite_type';

export interface CatalogObject {
  schema: string;
  name: string;
  kind: ObjectKind;
}

export interface Script {
  sql: string;
  notes: string[];
}

export type Identity = 'Always' | 'ByDefault';

export interface ColumnDef {
  name: string;
  type_name: string;
  not_null: boolean;
  default: string | null;
  identity: Identity | null;
  generated: string | null;
}

export interface ConstraintDef {
  name: string;
  definition: string;
  is_foreign_key: boolean;
}

export interface IndexDef {
  name: string;
  definition: string;
}

export interface TableDef {
  schema: string;
  name: string;
  columns: ColumnDef[];
  constraints: ConstraintDef[];
  indexes: IndexDef[];
}

/** What the table window asks of a column; the backend writes the SQL (spec 014). */
export type ColumnChange =
  | { action: 'add'; column: ColumnDef }
  | { action: 'change'; original: string; column: ColumnDef }
  | { action: 'drop'; original: string };

/** A constraint or index that goes with a dropped column. */
export interface ColumnDependent {
  name: string;
  definition: string;
}

/** What was picked in the Fields tab. */
export type ColumnRequest = { kind: 'add' } | { kind: 'change' | 'drop'; column: string };

/** `original` is the column's current name; null marks a new column. */
export interface ColumnEdit {
  original: string | null;
  column: ColumnDef;
}

export interface TableEdit {
  name: string;
  columns: ColumnEdit[];
  constraints: ConstraintDef[];
  indexes: IndexDef[];
}

export type ObjectChange =
  | {
      action: 'duplicate';
      target_schema: string;
      new_name: string;
      include_data: boolean;
      include_foreign_keys: boolean;
      include_triggers: boolean;
    }
  | { action: 'rename'; new_name: string; signature: string | null }
  | { action: 'drop'; cascade: boolean; signature: string | null };

export interface TriggerInfo {
  name: string;
  definition: string;
  timing: string;
  events: string;
  function: string;
  enabled: boolean;
}

export type TriggerChange =
  | { action: 'enable' | 'disable' | 'drop'; name: string }
  | { action: 'create'; sql: string }
  | { action: 'replace'; name: string; sql: string };

export interface ObjectRequest {
  schema: string;
  name: string;
  kind: ObjectKind;
  change: ObjectChange;
}

export interface AiProviderInfo {
  id: string;
  label: string;
  available: boolean;
}

export interface AiRequest {
  provider_id: string;
  task: string;
  current_sql: string | null;
  last_error: string | null;
}

export interface AiReply {
  text: string;
  sql: string | null;
}

export interface StatementSpan {
  from: number;
  to: number;
  text: string;
}

export interface MetadataHit {
  schema: string;
  name: string;
  kind: ObjectKind;
  column: string | null;
}

export type DependencyDirection = 'used_by' | 'depends_on';

export interface DependencyNode {
  schema: string;
  name: string;
  kind: ObjectKind;
  depth: number;
}

export type MaintenanceAction =
  | { kind: 'analyze' }
  | { kind: 'vacuum'; full: boolean; analyze: boolean }
  | { kind: 'reindex' }
  | { kind: 'truncate'; restart_identity: boolean; cascade: boolean };

export interface RoleDef {
  name: string;
  can_login: boolean;
  superuser: boolean;
  create_db: boolean;
  create_role: boolean;
  member_of: string[];
}

export type RoleOperation =
  | { op: 'create'; role: RoleDef }
  | { op: 'alter'; before: RoleDef; after: RoleDef }
  | { op: 'drop'; name: string }
  | { op: 'membership'; role: string; member: string; grant: boolean };

export type Privilege =
  'select' | 'insert' | 'update' | 'delete' | 'truncate' | 'references' | 'trigger' | 'usage';

export interface PrivilegeGrant {
  grantee: string;
  privilege: string;
  grantable: boolean;
}

export interface GrantRequest {
  schema: string;
  name: string;
  kind: ObjectKind;
  grantee: string | null;
  privileges: Privilege[];
  grant: boolean;
}

export interface BackendActivity {
  pid: number;
  user: string | null;
  database: string | null;
  application: string;
  client: string | null;
  state: string | null;
  wait: string | null;
  query: string;
  query_seconds: number | null;
  blocked_by: number[];
}

export interface PreparedTransaction {
  gid: string;
  owner: string;
  database: string;
  prepared_at: string;
}

export interface ImportTarget {
  server_id: string;
  database: string;
  schema: string;
  table: string;
}

export interface ImportRequest extends ImportTarget {
  path: string;
  sheet?: string;
  delimiter?: string;
  quote?: string;
  encoding?: 'utf8' | 'windows1252';
  has_header: boolean;
  skip_lines: number;
  format: { date_order: 'day_month_year' | 'iso'; decimal: string; null_text: string };
  mapping: (string | null)[] | null;
}

export interface ImportPreview {
  sheets: string[];
  delimiter: string | null;
  encoding: 'utf8' | 'windows1252' | null;
  columns: { name: string; type_name: string; required: boolean }[];
  headers: string[];
  mapping: (string | null)[];
  targets: string[];
  rows: (string | null)[][];
  total_rows: number;
  problems: string[];
}

export interface EditInfo {
  schema: string;
  table: string;
  columns: { name: string | null; editable: boolean; key: boolean; insertable: boolean }[];
  indexed_key: boolean;
  refusal: string | null;
}

export interface ColumnValue {
  column: string;
  value: string | null;
}

export interface RowEdit {
  key: ColumnValue[];
  changes: { column: string; old: string | null; new: string | null }[];
}

export interface TableEdits {
  schema: string;
  table: string;
  indexed_key: boolean;
  rows: RowEdit[];
  /** Per new row, only the columns the user gave a value. */
  inserts: ColumnValue[][];
  deletes: RowDelete[];
}

export interface RowDelete {
  key: ColumnValue[];
  /** What the other columns showed: a row changed since then is not deleted. */
  olds: ColumnValue[];
}

export interface TableField {
  name: string;
  type_name: string;
  nullable: boolean;
  default: string | null;
  /** 1-based position in the primary key. */
  key_position: number | null;
  comment: string | null;
}

export interface TableDataSql {
  /** At most one row more than the screen shows. */
  shown: string;
  /** Every matching row. */
  all: string;
}

// Spec 015: comparing two schemas.
export type DiffKind =
  'sequence' | 'table' | 'column' | 'constraint' | 'index' | 'view' | 'routine' | 'trigger';
export type DiffChange = 'only_in_source' | 'only_in_target' | 'different';

export interface SchemaRef {
  database: string;
  schema: string;
}

export interface Difference {
  id: string;
  kind: DiffKind;
  table: string | null;
  name: string;
  change: DiffChange;
  source: string | null;
  target: string | null;
  /** Sent back untouched when the script is built. */
  statements: { phase: string; sql: string }[];
  notes: string[];
  /** Removes something from the target. */
  destructive: boolean;
}

// Spec 016: ER diagram of a schema.
export interface ErColumn {
  name: string;
  type_name: string;
  primary_key: boolean;
  foreign_key: boolean;
}

export interface ErTable {
  name: string;
  kind?: 'table' | 'view' | 'matview';
  columns: ErColumn[];
}

export interface ErLink {
  name: string;
  from_table: string;
  from_columns: string[];
  to_schema: string;
  to_table: string;
  to_columns: string[];
}

export interface ErDiagram {
  schema: string;
  tables: ErTable[];
  links: ErLink[];
}

// Spec 017: copy tables between schemas.
export interface CopyChoice {
  source: string;
  target: string;
}

export interface CopyOptions {
  include_data: boolean;
  include_keys: boolean;
  include_foreign_keys: boolean;
}

export interface CopyRequest {
  server_id: string;
  source: SchemaRef;
  target: SchemaRef;
  choices: CopyChoice[];
  options: CopyOptions;
}

export interface CopyPreviewTable {
  source: string;
  target: string;
  conflict: boolean;
  rows: number;
}

export interface CopyPreview {
  tables: CopyPreviewTable[];
  sql: string;
  notes: string[];
}

export interface CopyProgress {
  table: string;
  done: number;
  total: number;
}

export interface CopiedTable {
  table: string;
  rows: number;
}

// Spec 018: master-detail panel.
export interface TableLink {
  name: string;
  /** Incoming: another table points at this one (its rows are children). */
  direction: 'incoming' | 'outgoing';
  child_schema: string;
  child_table: string;
  child_columns: string[];
  parent_schema: string;
  parent_table: string;
  parent_columns: string[];
}

// Spec 019: SQL monitor.
export type SqlOrigin =
  'editor' | 'grid' | 'navigator' | 'script' | 'import' | 'copy' | 'instance' | 'other';

export interface SqlEntry {
  id: number;
  at_ms: number;
  connection: string;
  origin: SqlOrigin;
  duration_ms: number;
  rows: number | null;
  sql: string;
  error: string | null;
  slow: boolean;
}
