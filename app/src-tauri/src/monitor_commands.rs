//! Spec 019: the SQL monitor. Records only while its window is open: `monitor_start` begins, and
//! `monitor_stop` ends and drops what was kept (AC155, AC157).
use mamutesql_core::sql_log::{SqlEntry, SqlReport, SqlRing, SqlSink};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::ipc::Channel;
use tauri::State;

type Listener = Box<dyn Fn(SqlEntry) + Send + Sync>;

#[derive(Default)]
struct Recording {
    ring: SqlRing,
    /// Present only while the window is open.
    listener: Option<Listener>,
}

/// The sink every session reports to.
#[derive(Default)]
pub struct SqlMonitor(Mutex<Recording>);

impl SqlMonitor {
    fn lock(&self) -> MutexGuard<'_, Recording> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn start(&self, listener: Listener) {
        let mut recording = self.lock();
        recording.ring.clear();
        recording.listener = Some(listener);
    }

    fn stop(&self) {
        let mut recording = self.lock();
        recording.listener = None;
        recording.ring.clear();
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

impl SqlSink for SqlMonitor {
    fn record(&self, connection: &str, report: SqlReport) {
        let mut recording = self.lock();
        let Some(listener) = recording.listener.take() else {
            return;
        };
        let entry = recording.ring.push(connection, now_ms(), report);
        listener(entry);
        recording.listener = Some(listener);
    }
}

#[tauri::command]
pub fn monitor_start(monitor: State<'_, std::sync::Arc<SqlMonitor>>, entries: Channel<SqlEntry>) {
    monitor.start(Box::new(move |entry| {
        // The window may be gone; the next stop clears the listener.
        let _ = entries.send(entry);
    }));
}

#[tauri::command]
pub fn monitor_stop(monitor: State<'_, std::sync::Arc<SqlMonitor>>) {
    monitor.stop();
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamutesql_core::sql_log::Origin;
    use std::sync::Arc;

    /// Collects what the window would have received.
    #[derive(Default)]
    struct FakeWindow(Mutex<Vec<SqlEntry>>);

    fn report(sql: &str) -> SqlReport {
        SqlReport {
            origin: Origin::Editor,
            duration_ms: 1,
            rows: None,
            sql: sql.into(),
            error: None,
        }
    }

    fn open(monitor: &SqlMonitor) -> Arc<FakeWindow> {
        let window = Arc::new(FakeWindow::default());
        let sink = window.clone();
        monitor.start(Box::new(move |entry| sink.0.lock().unwrap().push(entry)));
        window
    }

    #[test]
    fn nothing_is_recorded_before_the_window_opens() {
        let monitor = SqlMonitor::default();
        monitor.record("c", report("select 1"));
        let window = open(&monitor);
        assert!(window.0.lock().unwrap().is_empty());
        assert!(monitor.lock().ring.entries().is_empty());
    }

    #[test]
    fn an_open_window_receives_each_command_with_its_connection() {
        let monitor = SqlMonitor::default();
        let window = open(&monitor);
        monitor.record("u@h:1/db", report("select 1"));
        let seen = window.0.lock().unwrap();
        assert_eq!(
            (seen[0].connection.as_str(), seen[0].sql.as_str()),
            ("u@h:1/db", "select 1")
        );
        assert!(seen[0].at_ms > 0);
    }

    #[test]
    fn closing_stops_recording_and_drops_the_list() {
        let monitor = SqlMonitor::default();
        let window = open(&monitor);
        monitor.record("c", report("a"));
        monitor.stop();
        monitor.record("c", report("b"));
        assert_eq!(window.0.lock().unwrap().len(), 1);
        assert!(monitor.lock().ring.entries().is_empty());
    }

    #[test]
    fn passwords_never_reach_the_window() {
        let monitor = SqlMonitor::default();
        let window = open(&monitor);
        monitor.record("c", report("create role r password 'hunter2'"));
        assert!(!window.0.lock().unwrap()[0].sql.contains("hunter2"));
    }
}
