//! CREATE scripts for sequences and user-defined types. Pure rendering of catalog facts
//! (gathered by the driver), so it is testable without a server.
use crate::ddl::{qualified, Script, SCRIPT_NOTICE};
use crate::identifiers::{quote_identifier, quote_literal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceDef {
    pub schema: String,
    pub name: String,
    /// `smallint`, `integer` or `bigint`; `AS` is omitted for bigint so the script also runs on 9.6.
    pub data_type: String,
    pub start: i64,
    pub increment: i64,
    pub min: i64,
    pub max: i64,
    pub cache: i64,
    pub cycle: bool,
}

pub fn sequence_ddl(def: &SequenceDef) -> Script {
    let as_clause = if def.data_type == "bigint" {
        String::new()
    } else {
        format!("\n    AS {}", def.data_type)
    };
    let cycle = if def.cycle { "CYCLE" } else { "NO CYCLE" };
    let sql = format!(
        "{SCRIPT_NOTICE}\nCREATE SEQUENCE {}{as_clause}\n    START WITH {}\n    INCREMENT BY {}\n    MINVALUE {}\n    MAXVALUE {}\n    CACHE {}\n    {cycle};\n",
        qualified(&def.schema, &def.name),
        def.start,
        def.increment,
        def.min,
        def.max,
        def.cache,
    );
    Script {
        sql,
        notes: vec!["The current value and any OWNED BY link are not part of this script.".into()],
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainDef {
    pub schema: String,
    pub name: String,
    pub base_type: String,
    pub default: Option<String>,
    pub not_null: bool,
    /// `(constraint name, pg_get_constraintdef text)`, e.g. `("pos", "CHECK (VALUE > 0)")`.
    pub checks: Vec<(String, String)>,
}

pub fn domain_ddl(def: &DomainDef) -> Script {
    let mut sql = format!(
        "{SCRIPT_NOTICE}\nCREATE DOMAIN {} AS {}",
        qualified(&def.schema, &def.name),
        def.base_type
    );
    if let Some(default) = &def.default {
        sql.push_str(&format!("\n    DEFAULT {default}"));
    }
    if def.not_null {
        sql.push_str("\n    NOT NULL");
    }
    for (name, check) in &def.checks {
        sql.push_str(&format!(
            "\n    CONSTRAINT {} {check}",
            quote_identifier(name)
        ));
    }
    sql.push_str(";\n");
    Script {
        sql,
        notes: Vec::new(),
    }
}

pub fn enum_ddl(schema: &str, name: &str, labels: &[String]) -> Script {
    let items: Vec<String> = labels.iter().map(|label| quote_literal(label)).collect();
    Script {
        sql: format!(
            "{SCRIPT_NOTICE}\nCREATE TYPE {} AS ENUM ({});\n",
            qualified(schema, name),
            items.join(", ")
        ),
        notes: Vec::new(),
    }
}

/// `attributes` are `(name, format_type)` pairs in declaration order.
pub fn composite_ddl(schema: &str, name: &str, attributes: &[(String, String)]) -> Script {
    let items: Vec<String> = attributes
        .iter()
        .map(|(attribute, type_name)| format!("{} {type_name}", quote_identifier(attribute)))
        .collect();
    Script {
        sql: format!(
            "{SCRIPT_NOTICE}\nCREATE TYPE {} AS (\n    {}\n);\n",
            qualified(schema, name),
            items.join(",\n    ")
        ),
        notes: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bigint_sequence_omits_as_and_other_types_keep_it() {
        let mut def = SequenceDef {
            schema: "s".into(),
            name: "sq".into(),
            data_type: "bigint".into(),
            start: 1,
            increment: 1,
            min: 1,
            max: i64::MAX,
            cache: 1,
            cycle: false,
        };
        let big = sequence_ddl(&def).sql;
        assert!(big.contains("CREATE SEQUENCE \"s\".\"sq\"\n    START WITH 1"));
        assert!(big.contains("NO CYCLE;"));
        def.data_type = "integer".into();
        def.cycle = true;
        let small = sequence_ddl(&def).sql;
        assert!(small.contains("\n    AS integer\n") && small.contains("CYCLE;"));
    }

    #[test]
    fn domain_renders_default_not_null_and_named_checks() {
        let def = DomainDef {
            schema: "s".into(),
            name: "pos".into(),
            base_type: "integer".into(),
            default: Some("1".into()),
            not_null: true,
            checks: vec![("pos_check".into(), "CHECK ((VALUE > 0))".into())],
        };
        let sql = domain_ddl(&def).sql;
        assert!(sql.contains("CREATE DOMAIN \"s\".\"pos\" AS integer\n    DEFAULT 1\n    NOT NULL"));
        assert!(sql.contains("CONSTRAINT \"pos_check\" CHECK ((VALUE > 0));"));
    }

    #[test]
    fn enum_labels_are_quoted_literals_and_composites_keep_order() {
        let labels = ["a".to_string(), "it's".to_string()];
        assert!(enum_ddl("s", "mood", &labels)
            .sql
            .contains("ENUM ('a', 'it''s');"));
        let attributes = [
            ("x".to_string(), "integer".to_string()),
            ("y".to_string(), "text".to_string()),
        ];
        assert!(composite_ddl("s", "pt", &attributes)
            .sql
            .contains("(\n    \"x\" integer,\n    \"y\" text\n);"));
    }
}
