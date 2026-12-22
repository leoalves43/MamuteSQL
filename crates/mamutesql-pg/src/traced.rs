//! Spec 019: the one place every statement passes on its way to the server. It looks like the
//! `tokio_postgres::Client` calls the modules already make, so they keep their code; when a sink
//! is attached, each finished statement is reported with its time, rows and error.
use crate::session::driver_error;
use bytes::Buf;
use mamutesql_core::sql_log::{Origin, SqlReport, SqlSink};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio_postgres::types::ToSql;
use tokio_postgres::{
    Client, CopyInSink, CopyOutStream, Error, Row, SimpleQueryMessage, Statement,
};

type Params<'a> = &'a [&'a (dyn ToSql + Sync)];

struct Tap {
    sink: Arc<dyn SqlSink>,
    connection: String,
}

pub(crate) struct TracedClient {
    inner: Client,
    tap: Mutex<Option<Tap>>,
}

impl TracedClient {
    pub(crate) fn new(inner: Client) -> Self {
        Self {
            inner,
            tap: Mutex::new(None),
        }
    }

    pub(crate) fn attach(&self, sink: Arc<dyn SqlSink>, connection: String) {
        let mut tap = self
            .tap
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *tap = Some(Tap { sink, connection });
    }

    pub(crate) fn cancel_token(&self) -> tokio_postgres::CancelToken {
        self.inner.cancel_token()
    }

    /// The same calls, reported as coming from `origin`.
    pub(crate) fn tagged(&self, origin: Origin) -> Tagged<'_> {
        Tagged {
            client: self,
            origin,
        }
    }

    fn report(&self, origin: Origin, sql: &str, started: Instant, outcome: Outcome) {
        let tap = self
            .tap
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(tap) = tap.as_ref() else { return };
        tap.sink.record(
            &tap.connection,
            SqlReport {
                origin,
                duration_ms: started.elapsed().as_millis() as u64,
                rows: outcome.rows,
                sql: sql.to_string(),
                error: outcome.error,
            },
        );
    }

    pub(crate) async fn query(&self, sql: &str, params: Params<'_>) -> Result<Vec<Row>, Error> {
        self.tagged(Origin::Navigator).query(sql, params).await
    }

    pub(crate) async fn query_opt(
        &self,
        sql: &str,
        params: Params<'_>,
    ) -> Result<Option<Row>, Error> {
        self.tagged(Origin::Navigator).query_opt(sql, params).await
    }

    pub(crate) async fn simple_query(&self, sql: &str) -> Result<Vec<SimpleQueryMessage>, Error> {
        self.tagged(Origin::Navigator).simple_query(sql).await
    }

    pub(crate) async fn batch_execute(&self, sql: &str) -> Result<(), Error> {
        self.tagged(Origin::Navigator).batch_execute(sql).await
    }

    pub(crate) async fn prepare(&self, sql: &str) -> Result<Statement, Error> {
        self.tagged(Origin::Navigator).prepare(sql).await
    }
}

/// What a statement came to, for the report.
struct Outcome {
    rows: Option<u64>,
    error: Option<String>,
}

fn outcome<T>(result: &Result<T, Error>, rows: impl Fn(&T) -> Option<u64>) -> Outcome {
    match result {
        Ok(value) => Outcome {
            rows: rows(value),
            error: None,
        },
        Err(error) => Outcome {
            rows: None,
            error: Some(driver_error("sql", error).reason),
        },
    }
}

pub(crate) struct Tagged<'a> {
    client: &'a TracedClient,
    origin: Origin,
}

impl Tagged<'_> {
    pub(crate) async fn query(&self, sql: &str, params: Params<'_>) -> Result<Vec<Row>, Error> {
        let started = Instant::now();
        let result = self.client.inner.query(sql, params).await;
        let seen = outcome(&result, |rows| Some(rows.len() as u64));
        self.client.report(self.origin, sql, started, seen);
        result
    }

    pub(crate) async fn query_one(&self, sql: &str, params: Params<'_>) -> Result<Row, Error> {
        let started = Instant::now();
        let result = self.client.inner.query_one(sql, params).await;
        self.client
            .report(self.origin, sql, started, outcome(&result, |_| Some(1)));
        result
    }

    pub(crate) async fn query_opt(
        &self,
        sql: &str,
        params: Params<'_>,
    ) -> Result<Option<Row>, Error> {
        let started = Instant::now();
        let result = self.client.inner.query_opt(sql, params).await;
        let seen = outcome(&result, |row| Some(u64::from(row.is_some())));
        self.client.report(self.origin, sql, started, seen);
        result
    }

    /// Rows are the data rows of every statement in the text.
    pub(crate) async fn simple_query(&self, sql: &str) -> Result<Vec<SimpleQueryMessage>, Error> {
        let started = Instant::now();
        let result = self.client.inner.simple_query(sql).await;
        let seen = outcome(&result, |messages| Some(data_rows(messages)));
        self.client.report(self.origin, sql, started, seen);
        result
    }

    pub(crate) async fn batch_execute(&self, sql: &str) -> Result<(), Error> {
        let started = Instant::now();
        let result = self.client.inner.batch_execute(sql).await;
        self.client
            .report(self.origin, sql, started, outcome(&result, |_| None));
        result
    }

    pub(crate) async fn prepare(&self, sql: &str) -> Result<Statement, Error> {
        let started = Instant::now();
        let result = self.client.inner.prepare(sql).await;
        self.client
            .report(self.origin, sql, started, outcome(&result, |_| None));
        result
    }

    /// Reported when the COPY is opened: its time and rows are those of the whole transfer, which
    /// the stream's owner knows and this wrapper does not.
    pub(crate) async fn copy_in<U>(&self, sql: &str) -> Result<CopyInSink<U>, Error>
    where
        U: Buf + 'static + Send,
    {
        let started = Instant::now();
        let result = self.client.inner.copy_in::<_, U>(sql).await;
        self.client
            .report(self.origin, sql, started, outcome(&result, |_| None));
        result
    }

    pub(crate) async fn copy_out(&self, sql: &str) -> Result<CopyOutStream, Error> {
        let started = Instant::now();
        let result = self.client.inner.copy_out(sql).await;
        self.client
            .report(self.origin, sql, started, outcome(&result, |_| None));
        result
    }
}

fn data_rows(messages: &[SimpleQueryMessage]) -> u64 {
    let rows = messages
        .iter()
        .filter(|message| matches!(message, SimpleQueryMessage::Row(_)))
        .count();
    rows as u64
}
