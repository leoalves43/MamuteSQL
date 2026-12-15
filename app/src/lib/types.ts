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
  | { kind: 'xml' };

export interface ExportSummary {
  rows: number;
  path: string;
}

export type ObjectKind =
  'table' | 'view' | 'materialized_view' | 'sequence' | 'foreign_table' | 'function' | 'procedure';

export interface CatalogObject {
  schema: string;
  name: string;
  kind: ObjectKind;
}

export interface Script {
  sql: string;
  notes: string[];
}

export interface DuplicateRequest {
  schema: string;
  name: string;
  target_schema: string;
  new_name: string;
  include_data: boolean;
  include_foreign_keys: boolean;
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
