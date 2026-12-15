//! Turns the simple-query message stream into one `ResultSet` per statement.
use mamutesql_core::driver::ResultSet;
use tokio_postgres::SimpleQueryMessage;

pub fn collect_result_sets(messages: Vec<SimpleQueryMessage>) -> Vec<ResultSet> {
    let mut finished = Vec::new();
    let mut current = ResultSet::default();
    for message in messages {
        match message {
            SimpleQueryMessage::RowDescription(columns) => {
                current.columns = columns
                    .iter()
                    .map(|column| column.name().to_string())
                    .collect();
            }
            SimpleQueryMessage::Row(row) => {
                current.rows.push(
                    (0..row.len())
                        .map(|index| row.get(index).map(str::to_string))
                        .collect(),
                );
            }
            SimpleQueryMessage::CommandComplete(count) => {
                current.rows_affected = count;
                finished.push(std::mem::take(&mut current));
            }
            _ => {}
        }
    }
    finished
}
