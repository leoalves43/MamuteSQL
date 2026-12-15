// Typed wrappers over the Tauri commands (see app/src-tauri/src/commands.rs).
import { invoke } from '@tauri-apps/api/core';
import { save } from '@tauri-apps/plugin-dialog';
import { mockApi } from './mock';
import type {
  AiProviderInfo,
  AiReply,
  AiRequest,
  CatalogObject,
  DuplicateRequest,
  DependencyDirection,
  DependencyNode,
  GrantRequest,
  MaintenanceAction,
  PrivilegeGrant,
  RoleDef,
  RoleOperation,
  MetadataHit,
  StatementSpan,
  TableDef,
  TableEdit,
  ExportFormat,
  ExportSummary,
  Finding,
  ObjectKind,
  ParamValue,
  ProbeRequest,
  ProbeResult,
  QueryOutcome,
  Script,
  ServerEntry,
  TableColumns,
} from './types';

export interface Api {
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
  ): Promise<ExportSummary>;
  listObjects(sessionId: string, schema: string): Promise<CatalogObject[]>;
  objectDdl(sessionId: string, schema: string, name: string, kind: ObjectKind): Promise<Script>;
  duplicateScript(sessionId: string, request: DuplicateRequest): Promise<Script>;
  splitScript(sql: string): Promise<StatementSpan[]>;
  searchMetadata(sessionId: string, text: string): Promise<MetadataHit[]>;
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
}

const tauriApi: Api = {
  listServers: () => invoke('list_servers'),
  saveServer: (server, password) => invoke('save_server', { server, password }),
  deleteServer: (id) => invoke('delete_server', { id }),
  probeServer: (request) => invoke('probe_server', { request }),
  openSession: (serverId, database) => invoke('open_session', { serverId, database }),
  closeSession: (sessionId) => invoke('close_session', { sessionId }),
  queryParams: (sql, prefix) => invoke('query_params', { sql, prefix }),
  runQuery: (sessionId, sql, prefix, values) =>
    invoke('run_query', { sessionId, sql, prefix, values }),
  cancelQuery: (sessionId) => invoke('cancel_query', { sessionId }),
  listSchemas: (sessionId) => invoke('list_schemas', { sessionId }),
  getSearchPath: (sessionId) => invoke('get_search_path', { sessionId }),
  setSearchPath: (sessionId, schemas) => invoke('set_search_path', { sessionId, schemas }),
  listColumns: (sessionId, schemas) => invoke('list_columns', { sessionId, schemas }),
  checkSql: (sql) => invoke('check_sql', { sql }),
  exportQuery: (sessionId, sql, prefix, values, format, path) =>
    invoke('export_query', { sessionId, sql, prefix, values, format, path }),
  listObjects: (sessionId, schema) => invoke('list_objects', { sessionId, schema }),
  objectDdl: (sessionId, schema, name, kind) =>
    invoke('object_ddl', { sessionId, schema, name, kind }),
  duplicateScript: (sessionId, request) => invoke('duplicate_script', { sessionId, request }),
  splitScript: (sql) => invoke('split_script', { sql }),
  searchMetadata: (sessionId, text) => invoke('search_metadata', { sessionId, text }),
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
  pickSavePath: (defaultName, extension) =>
    save({
      defaultPath: defaultName,
      filters: [{ name: extension.toUpperCase(), extensions: [extension] }],
    }),
};

const insideTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export const api: Api = insideTauri ? tauriApi : mockApi;
