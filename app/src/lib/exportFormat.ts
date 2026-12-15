import type { ExportFormat } from './types';
import { t } from './i18n/index.svelte';

export type ExportKind = ExportFormat['kind'];

export interface ExportChoice {
  kind: ExportKind;
  delimiter: string;
  bom: boolean;
  table: string;
}

export const EXPORT_KINDS: ExportKind[] = ['xlsx', 'csv', 'json', 'sql', 'html', 'xml', 'pdf'];

/** Defaults suit Brazilian Excel: semicolon-separated CSV with a BOM so accents open correctly. */
export const defaultChoice: ExportChoice = { kind: 'xlsx', delimiter: ';', bom: true, table: '' };

export function buildFormat(choice: ExportChoice): ExportFormat {
  switch (choice.kind) {
    case 'csv':
      return { kind: 'csv', delimiter: choice.delimiter, bom: choice.bom };
    case 'sql':
      return { kind: 'sql', table: choice.table.trim() };
    default:
      return { kind: choice.kind };
  }
}

/** Empty list means the choice is complete. */
export function validateChoice(choice: ExportChoice): string[] {
  if (choice.kind === 'sql' && !choice.table.trim()) {
    return [t('ex.tableEmpty')];
  }
  if (choice.kind === 'csv' && choice.delimiter.length !== 1) {
    return [t('ex.delimiterInvalid', { delimiter: choice.delimiter })];
  }
  return [];
}

export function defaultFileName(kind: ExportKind, baseName: string): string {
  const safe = baseName.replace(/[^\p{L}\p{N}_-]+/gu, '_').replace(/^_+|_+$/g, '') || 'query';
  return `${safe}.${kind}`;
}
