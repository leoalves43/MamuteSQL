import { format } from 'sql-formatter';

function escapeRegex(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/**
 * Pretty-prints PostgreSQL text. `:name` parameters (with the user's prefix) are kept as single
 * tokens and `::` casts are never mistaken for them. Returns the input unchanged when the
 * formatter rejects it, so a half-typed statement is never destroyed.
 * Example: `formatSql('select :id', ':')` -> `'SELECT\n  :id'`.
 */
export function formatSql(sql: string, prefix: string): string {
  const parameter = `${escapeRegex(prefix)}[A-Za-z_][A-Za-z0-9_]*`;
  try {
    return format(sql, {
      language: 'postgresql',
      keywordCase: 'upper',
      paramTypes: { custom: [{ regex: parameter }] },
    });
  } catch {
    return sql;
  }
}
