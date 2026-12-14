import type { Finding } from './types';

/** One plain sentence per finding, shown in the confirmation dialog. */
export function describeFinding(finding: Finding): string {
  const where = `Statement ${finding.statement}`;
  switch (finding.risk.kind) {
    case 'delete_without_where':
      return `${where}: DELETE without WHERE removes every row of the table.`;
    case 'update_without_where':
      return `${where}: UPDATE without WHERE changes every row of the table.`;
    case 'drop':
      return `${where}: DROP ${finding.risk.object.toUpperCase()} permanently removes it.`;
    case 'truncate':
      return `${where}: TRUNCATE empties the whole table at once.`;
  }
}
