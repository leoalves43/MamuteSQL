import type { Api } from './api';
import { buildFormat, defaultFileName, type ExportChoice } from './exportFormat';
import { isEmptyFilter } from './resultFilter';
import type { ExportSummary, ParamValue, ResultFilter } from './types';

export interface ExportRequest {
  session(): Promise<string>;
  sql: string;
  prefix: string;
  values: Record<string, ParamValue>;
  filter: ResultFilter;
  title: string;
  choice: ExportChoice;
  /** Said when the statement must not run a second time. */
  rerunRefusal: string;
}

/**
 * Asks where to save and exports all rows of the statement; null when the user picks no file.
 *
 * `const summary = await exportRun(api, request);`
 */
export async function exportRun(
  api: Pick<Api, 'checkSql' | 'pickSavePath' | 'exportQuery'>,
  request: ExportRequest,
): Promise<ExportSummary | null> {
  const { sql, choice, filter } = request;
  // Exporting re-executes the statement, so refuse anything that would change data twice.
  if ((await api.checkSql(sql)).length > 0) throw request.rerunRefusal;
  const path = await api.pickSavePath(defaultFileName(choice.kind, request.title), choice.kind);
  if (!path) return null;
  return api.exportQuery(
    await request.session(),
    sql,
    request.prefix,
    request.values,
    buildFormat(choice),
    path,
    isEmptyFilter(filter) ? undefined : filter,
  );
}
