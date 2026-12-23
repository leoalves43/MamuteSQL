// Typed wrappers over the Tauri commands (see app/src-tauri/src/commands.rs).
import { Channel, invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open, save } from '@tauri-apps/plugin-dialog';
import { relaunch } from '@tauri-apps/plugin-process';
import { check } from '@tauri-apps/plugin-updater';
import { tauriServerConfig, type ServerConfigApi } from './serverConfigApi';
import type { UpdateBackend } from './appUpdate.svelte';
import { tauriUpdate } from './tauriUpdate';
import { mockApi } from './mock';
import { tauriTransfer, type TransferBackend } from './backupApi';
import type {
  AiProviderInfo,
  AiReply,
  EditInfo,
  TableEdits,
  TableDataSql,
  TableField,
  ImportPreview,
  ImportRequest,
  AiRequest,
  CatalogObject,
  ObjectRequest,
  TriggerChange,
  TriggerInfo,
  DependencyDirection,
  DependencyNode,
  BackendActivity,
  GrantRequest,
  PreparedTransaction,
  MaintenanceAction,
  PrivilegeGrant,
  RoleDef,
  RoleOperation,
  MetadataHit,
  StatementSpan,
  TableDef,
  ColumnChange,
  ColumnDependent,
  CopiedTable,
  CopyPreview,
  CopyProgress,
  CopyRequest,
  Difference,
  ErDiagram,
  TableEdit,
  ExportFormat,
  ExportSummary,
  Finding,
  ObjectKind,
  ParamValue,
  ProbeRequest,
  ProbeResult,
  QueryOutcome,
  ResultFilter,
  SchemaRef,
  SqlEntry,
  TableLink,
  Script,
  ServerEntry,
  TableColumns,
} from './types';

export interface Api {
  update: UpdateBackend;
  transfer: TransferBackend;
  serverConfig: ServerConfigApi;
  /** Asked when the window is about to close; false keeps it open. */
  onCloseRequested(mayClose: () => Promise<boolean>): Promise<void>;
  listServers(): Promise<ServerEntry[]>;
  saveServer(server: ServerEntry, password?: string): Promise<void>;
  deleteServer(id: string): Promise<void>;
  probeServer(request: ProbeRequest): Promise<ProbeResult>;
  openSession(serverId: string, database: string): Promise<string>;
  closeSession(sessionId: string): Promise<void>;
  queryParams(sql: string, prefix: string): Promise<string[]>;
  runQuery(
    sessionId: string,
    sql: string,
    prefix: string,
    values: Record<string, ParamValue>,
    filter?: ResultFilter,
    /** Who asks, for the SQL monitor: the editor by default. */
    origin?: 'grid' | 'script',
  ): Promise<QueryOutcome>;
  cancelQuery(sessionId: string): Promise<void>;
  listSchemas(sessionId: string): Promise<string[]>;
  getSearchPath(sessionId: string): Promise<string[]>;
  setSearchPath(sessionId: string, schemas: string[]): Promise<void>;
  listColumns(sessionId: string, schemas: string[]): Promise<TableColumns[]>;
  checkSql(sql: string): Promise<Finding[]>;
  exportQuery(
    sessionId: string,
    sql: string,
    prefix: string,
    values: Record<string, ParamValue>,
    format: ExportFormat,
    path: string,
    filter?: ResultFilter,
  ): Promise<ExportSummary>;
  listObjects(sessionId: string, schema: string): Promise<CatalogObject[]>;
  objectDdl(sessionId: string, schema: string, name: string, kind: ObjectKind): Promise<Script>;
  objectSignatures(
    sessionId: string,
    schema: string,
    name: string,
    kind: ObjectKind,
  ): Promise<string[]>;
  objectChangeScript(sessionId: string, request: ObjectRequest): Promise<Script>;
  tableTriggers(sessionId: string, schema: string, name: string): Promise<TriggerInfo[]>;
  triggerChangeScript(schema: string, table: string, change: TriggerChange): Promise<string>;
  applyTriggerChange(
    serverId: string,
    database: string,
    schema: string,
    table: string,
    change: TriggerChange,
  ): Promise<void>;
  dropDependents(
    serverId: string,
    database: string,
    request: ObjectRequest,
  ): Promise<string | null>;
  applyObjectChange(serverId: string, database: string, request: ObjectRequest): Promise<void>;
  splitScript(sql: string): Promise<StatementSpan[]>;
  searchMetadata(sessionId: string, text: string): Promise<MetadataHit[]>;
  listActivity(sessionId: string): Promise<BackendActivity[]>;
  listPreparedTransactions(sessionId: string): Promise<PreparedTransaction[]>;
  /** Cancels the running query of `pid`, or ends its connection; false when nothing was signalled. */
  signalBackend(sessionId: string, pid: number, terminate: boolean): Promise<boolean>;
  preparedScript(gid: string, commit: boolean): Promise<Script>;
  listRoles(sessionId: string): Promise<RoleDef[]>;
  objectPrivileges(sessionId: string, schema: string, name: string): Promise<PrivilegeGrant[]>;
  roleScript(operation: RoleOperation): Promise<Script>;
  grantScript(request: GrantRequest): Promise<Script>;
  maintenanceScript(
    action: MaintenanceAction,
    schema: string,
    name: string,
    kind: ObjectKind,
  ): Promise<Script>;
  dependencyTree(
    sessionId: string,
    schema: string,
    name: string,
    direction: DependencyDirection,
  ): Promise<DependencyNode[]>;
  tableDefinition(sessionId: string, schema: string, name: string): Promise<TableDef>;
  alterTableScript(
    sessionId: string,
    schema: string,
    name: string,
    edit: TableEdit,
  ): Promise<Script>;
  aiProviders(): Promise<AiProviderInfo[]>;
  aiAsk(sessionId: string, request: AiRequest): Promise<AiReply>;
  /** Native "save as" dialog; null when the user cancels. */
  pickSavePath(defaultName: string, extension: string): Promise<string | null>;
  writeSettingsFile(path: string, content: string): Promise<void>;
  pickImportPath(): Promise<string | null>;
  tableComment(sessionId: string, schema: string, table: string): Promise<string | null>;
  columnChangeScript(
    sessionId: string,
    schema: string,
    table: string,
    change: ColumnChange,
  ): Promise<Script>;
  columnDependents(
    sessionId: string,
    schema: string,
    table: string,
    column: string,
  ): Promise<ColumnDependent[]>;
  applyColumnChange(
    serverId: string,
    database: string,
    schema: string,
    table: string,
    change: ColumnChange,
  ): Promise<void>;
  compareSchemaNames(serverId: string, database: string): Promise<string[]>;
  compareSchemas(serverId: string, source: SchemaRef, target: SchemaRef): Promise<Difference[]>;
  compareScript(target: SchemaRef, chosen: Difference[]): Promise<string>;
  copyTableNames(serverId: string, database: string, schema: string): Promise<string[]>;
  copyPreview(request: CopyRequest): Promise<CopyPreview>;
  copyRun(
    copyId: string,
    request: CopyRequest,
    confirm: string | null,
    onProgress: (step: CopyProgress) => void,
  ): Promise<CopiedTable[]>;
  copyCancel(copyId: string): Promise<void>;
  monitorStart(onEntry: (entry: SqlEntry) => void): Promise<void>;
  monitorStop(): Promise<void>;
  tableLinks(
    serverId: string,
    database: string,
    schema: string,
    table: string,
  ): Promise<TableLink[]>;
  detailCondition(
    columns: string[],
    values: (string | null)[],
    nullsMatch: boolean,
  ): Promise<string | null>;
  detailCountSql(schema: string, table: string, condition: string): Promise<string>;
  /** `views` adds views and materialized views (the query builder). */
  erDiagram(
    serverId: string,
    database: string,
    schema: string,
    views?: boolean,
  ): Promise<ErDiagram>;
  importPreview(request: ImportRequest): Promise<ImportPreview>;
  importRun(importId: string, request: ImportRequest): Promise<number>;
  importCancel(importId: string): Promise<void>;
  editInfo(
    serverId: string,
    sessionId: string,
    sql: string,
    prefix: string,
    values: Record<string, ParamValue>,
  ): Promise<EditInfo>;
  previewEdits(edits: TableEdits): Promise<string[]>;
  saveEdits(serverId: string, database: string, edits: TableEdits): Promise<void>;
  tableFields(sessionId: string, schema: string, table: string): Promise<TableField[]>;
  tableDataSql(
    schema: string,
    table: string,
    key: string[],
    filter: ResultFilter,
  ): Promise<TableDataSql>;
}

const tauriApi: Api = {
  update: tauriUpdate({ check, relaunch, canSelfUpdate: () => invoke('can_self_update') }),
  transfer: tauriTransfer,
  serverConfig: tauriServerConfig,
  tableComment: (sessionId, schema, table) => invoke('table_comment', { sessionId, schema, table }),
  columnChangeScript: (sessionId, schema, table, change) =>
    invoke('column_change_script', { sessionId, schema, table, change }),
  columnDependents: (sessionId, schema, table, column) =>
    invoke('column_dependents', { sessionId, schema, table, column }),
  compareSchemaNames: (serverId, database) =>
    invoke('compare_schema_names', { serverId, database }),
  compareSchemas: (serverId, source, target) =>
    invoke('compare_schemas', { serverId, source, target }),
  compareScript: (target, chosen) => invoke('compare_script', { target, chosen }),
  copyTableNames: (serverId, database, schema) =>
    invoke('copy_table_names', { serverId, database, schema }),
  copyPreview: (request) => invoke('copy_preview', { request }),
  copyRun: (copyId, request, confirm, onProgress) => {
    const progress = new Channel<CopyProgress>();
    progress.onmessage = onProgress;
    return invoke('copy_run', { copyId, request, confirm, progress });
  },
  copyCancel: (copyId) => invoke('copy_cancel', { copyId }),
  monitorStart: (onEntry) => {
    const entries = new Channel<SqlEntry>();
    entries.onmessage = onEntry;
    return invoke('monitor_start', { entries });
  },
  monitorStop: () => invoke('monitor_stop'),
  tableLinks: (serverId, database, schema, table) =>
    invoke('table_links', { serverId, database, schema, table }),
  detailCondition: (columns, values, nullsMatch) =>
    invoke('detail_condition', { columns, values, nullsMatch }),
  detailCountSql: (schema, table, condition) =>
    invoke('detail_count_sql', { schema, table, condition }),
  erDiagram: (serverId, database, schema, views) =>
    invoke('er_diagram', { serverId, database, schema, views }),
  applyColumnChange: (serverId, database, schema, table, change) =>
    invoke('apply_column_change', { serverId, database, schema, table, change }),
  onCloseRequested: async (mayClose) => {
    await getCurrentWindow().onCloseRequested(async (event) => {
      if (!(await mayClose())) event.preventDefault();
    });
  },
  listServers: () => invoke('list_servers'),
  saveServer: (server, password) => invoke('save_server', { server, password }),
  deleteServer: (id) => invoke('delete_server', { id }),
  probeServer: (request) => invoke('probe_server', { request }),
  openSession: (serverId, database) => invoke('open_session', { serverId, database }),
  closeSession: (sessionId) => invoke('close_session', { sessionId }),
  queryParams: (sql, prefix) => invoke('query_params', { sql, prefix }),
  runQuery: (sessionId, sql, prefix, values, filter, origin) =>
    invoke('run_query', { sessionId, sql, prefix, values, filter, origin }),
  cancelQuery: (sessionId) => invoke('cancel_query', { sessionId }),
  listSchemas: (sessionId) => invoke('list_schemas', { sessionId }),
  getSearchPath: (sessionId) => invoke('get_search_path', { sessionId }),
  setSearchPath: (sessionId, schemas) => invoke('set_search_path', { sessionId, schemas }),
  listColumns: (sessionId, schemas) => invoke('list_columns', { sessionId, schemas }),
  checkSql: (sql) => invoke('check_sql', { sql }),
  exportQuery: (sessionId, sql, prefix, values, format, path, filter) =>
    invoke('export_query', { sessionId, sql, prefix, values, format, path, filter }),
  listObjects: (sessionId, schema) => invoke('list_objects', { sessionId, schema }),
  objectDdl: (sessionId, schema, name, kind) =>
    invoke('object_ddl', { sessionId, schema, name, kind }),
  objectSignatures: (sessionId, schema, name, kind) =>
    invoke('object_signatures', { sessionId, schema, name, kind }),
  objectChangeScript: (sessionId, request) =>
    invoke('object_change_script', { sessionId, request }),
  tableTriggers: (sessionId, schema, name) => invoke('table_triggers', { sessionId, schema, name }),
  triggerChangeScript: (schema, table, change) =>
    invoke('trigger_change_script', { schema, table, change }),
  applyTriggerChange: (serverId, database, schema, table, change) =>
    invoke('apply_trigger_change', { serverId, database, schema, table, change }),
  dropDependents: (serverId, database, request) =>
    invoke('drop_dependents', { serverId, database, request }),
  applyObjectChange: (serverId, database, request) =>
    invoke('apply_object_change', { serverId, database, request }),
  splitScript: (sql) => invoke('split_script', { sql }),
  searchMetadata: (sessionId, text) => invoke('search_metadata', { sessionId, text }),
  listActivity: (sessionId) => invoke('list_activity', { sessionId }),
  listPreparedTransactions: (sessionId) => invoke('list_prepared_transactions', { sessionId }),
  signalBackend: (sessionId, pid, terminate) =>
    invoke('signal_backend', { sessionId, pid, terminate }),
  preparedScript: (gid, commit) => invoke('prepared_script', { gid, commit }),
  listRoles: (sessionId) => invoke('list_roles', { sessionId }),
  objectPrivileges: (sessionId, schema, name) =>
    invoke('object_privileges', { sessionId, schema, name }),
  roleScript: (operation) => invoke('role_script', { operation }),
  grantScript: (request) => invoke('grant_script', { request }),
  maintenanceScript: (action, schema, name, kind) =>
    invoke('maintenance_script', { action, schema, name, kind }),
  dependencyTree: (sessionId, schema, name, direction) =>
    invoke('dependency_tree', { sessionId, schema, name, direction }),
  tableDefinition: (sessionId, schema, name) =>
    invoke('table_definition', { sessionId, schema, name }),
  alterTableScript: (sessionId, schema, name, edit) =>
    invoke('alter_table_script', { sessionId, schema, name, edit }),
  aiProviders: () => invoke('ai_providers'),
  aiAsk: (sessionId, request) => invoke('ai_ask', { sessionId, request }),
  writeSettingsFile: (path, content) => invoke('write_settings_file', { path, content }),
  pickImportPath: () =>
    open({ multiple: false, filters: [{ name: 'CSV, XLSX', extensions: ['csv', 'txt', 'xlsx'] }] }),
  importPreview: (request) => invoke('import_preview', { request }),
  importRun: (importId, request) => invoke('import_run', { importId, request }),
  importCancel: (importId) => invoke('import_cancel', { importId }),
  editInfo: (serverId, sessionId, sql, prefix, values) =>
    invoke('edit_info', { serverId, sessionId, sql, prefix, values }),
  previewEdits: (edits) => invoke('preview_edits', { edits }),
  saveEdits: (serverId, database, edits) => invoke('save_edits', { serverId, database, edits }),
  tableFields: (sessionId, schema, table) => invoke('table_fields', { sessionId, schema, table }),
  tableDataSql: (schema, table, key, filter) =>
    invoke('table_data_sql', { schema, table, key, filter }),
  pickSavePath: (defaultName, extension) =>
    save({
      defaultPath: defaultName,
      filters: [{ name: extension.toUpperCase(), extensions: [extension] }],
    }),
};

const insideTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export const api: Api = insideTauri ? tauriApi : mockApi;
