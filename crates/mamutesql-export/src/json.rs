use mamutesql_core::driver::ResultSet;
use serde_json::{Map, Value};

/// Array of objects keyed by column name; duplicate names get `_2`, `_3`... so no data is lost.
/// Cells stay strings (the driver returns text), NULL becomes `null`.
pub fn render(set: &ResultSet) -> Result<Vec<u8>, serde_json::Error> {
    let names = unique_names(&set.columns);
    let rows: Vec<Value> = set
        .rows
        .iter()
        .map(|row| Value::Object(to_object(&names, row)))
        .collect();
    serde_json::to_vec_pretty(&rows)
}

fn to_object(names: &[String], row: &[Option<String>]) -> Map<String, Value> {
    let pairs = names.iter().zip(row).map(|(name, cell)| {
        (
            name.clone(),
            cell.clone().map_or(Value::Null, Value::String),
        )
    });
    pairs.collect()
}

pub(crate) fn unique_names(columns: &[String]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for column in columns {
        let mut name = column.clone();
        let mut counter = 2;
        while seen.contains(&name) {
            name = format!("{column}_{counter}");
            counter += 1;
        }
        seen.push(name);
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_become_objects_with_null_and_deduplicated_names() {
        let set = ResultSet {
            columns: vec!["a".into(), "a".into(), "b".into()],
            rows: vec![vec![Some("1".into()), Some("2".into()), None]],
            ..ResultSet::default()
        };
        let parsed: Value = serde_json::from_slice(&render(&set).unwrap()).unwrap();
        assert_eq!(parsed[0]["a"], "1");
        assert_eq!(parsed[0]["a_2"], "2");
        assert_eq!(parsed[0]["b"], Value::Null);
    }

    #[test]
    fn empty_result_is_an_empty_array() {
        assert_eq!(render(&ResultSet::default()).unwrap(), b"[]");
    }
}
