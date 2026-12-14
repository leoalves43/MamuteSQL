// Mirrors the serde types in mamute-core (connection.rs) and the Tauri commands.
export type SslMode = 'disable' | 'prefer' | 'require';
export type Environment = 'dev' | 'staging' | 'prod';

export interface DatabaseEntry {
  name: string;
  alias?: string;
  schemas: string[];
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
}

export interface ProbeRequest {
  server_id?: string;
  host: string;
  port: number;
  user: string;
  ssl_mode: SslMode;
  password?: string;
  database?: string;
}

export interface ProbeResult {
  version: string;
  databases: string[];
}
