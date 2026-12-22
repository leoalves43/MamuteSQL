// The demo (?demo) stand-in for the SQL monitor: a few commands, one after another.
import type { SqlEntry } from './types';

const SAMPLES: Pick<SqlEntry, 'origin' | 'sql' | 'rows' | 'duration_ms' | 'error'>[] = [
  {
    origin: 'editor',
    sql: 'select * from geo.orders where id = 7',
    rows: 1,
    duration_ms: 4,
    error: null,
  },
  {
    origin: 'navigator',
    sql: "select c.relname from pg_class c where c.relkind = 'r'",
    rows: 12,
    duration_ms: 9,
    error: null,
  },
  {
    origin: 'grid',
    sql: 'SELECT * FROM "geo"."orders"\nORDER BY "id" DESC\nLIMIT 1001',
    rows: 1001,
    duration_ms: 1480,
    error: null,
  },
  {
    origin: 'editor',
    sql: 'select * from geo.missing',
    rows: null,
    duration_ms: 2,
    error: 'ERROR: relation "geo.missing" does not exist',
  },
  {
    origin: 'copy',
    sql: 'copy "stage"."orders" ("id", "name") from stdin',
    rows: null,
    duration_ms: 6,
    error: null,
  },
];

/** Sends a sample now and then; the timer is stopped by the monitor's stop. */
export function startDemoMonitor(
  onEntry: (entry: SqlEntry) => void,
): ReturnType<typeof setInterval> {
  let id = 0;
  const send = () => {
    const sample = SAMPLES[id % SAMPLES.length]!;
    id += 1;
    onEntry({
      ...sample,
      id,
      at_ms: Date.now(),
      connection: 'demo@localhost:5432/geo',
      slow: sample.duration_ms >= 1000,
    });
  };
  send();
  return setInterval(send, 1500);
}
