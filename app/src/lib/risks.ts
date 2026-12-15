import type { Finding } from './types';
import { t } from './i18n/index.svelte';

/** One plain sentence per finding, shown in the confirmation dialog. */
export function describeFinding(finding: Finding): string {
  const where = t('risk.statement', { n: finding.statement });
  switch (finding.risk.kind) {
    case 'delete_without_where':
      return t('risk.deleteNoWhere', { where });
    case 'update_without_where':
      return t('risk.updateNoWhere', { where });
    case 'drop':
      return t('risk.drop', { where, object: finding.risk.object.toUpperCase() });
    case 'truncate':
      return t('risk.truncate', { where });
  }
}
