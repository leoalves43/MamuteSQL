//! Spec 015: what one schema holds, as the catalog reports it. Pure data plus the text clean-up
//! that makes two schemas comparable; the driver fills it, `schema_diff` compares it.
use crate::ddl::TableDef;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerDef {
    pub table: String,
    pub name: String,
    /// `pg_get_triggerdef` text.
    pub definition: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewDef {
    pub name: String,
    pub materialized: bool,
    /// `pg_get_viewdef` text: the SELECT.
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineDef {
    pub name: String,
    /// `pg_get_function_identity_arguments`, e.g. `integer, text`.
    pub arguments: String,
    pub is_procedure: bool,
    /// `pg_get_functiondef` text.
    pub definition: String,
}

/// Parameters of a sequence; absent on servers older than 10, which only tell it exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SequenceOptions {
    pub data_type: String,
    pub start: i64,
    pub minimum: i64,
    pub maximum: i64,
    pub increment: i64,
    pub cycle: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SequenceDef {
    pub name: String,
    pub options: Option<SequenceOptions>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSnapshot {
    pub schema: String,
    pub tables: Vec<TableDef>,
    pub triggers: Vec<TriggerDef>,
    pub views: Vec<ViewDef>,
    pub routines: Vec<RoutineDef>,
    pub sequences: Vec<SequenceDef>,
}

impl SchemaSnapshot {
    /// The same snapshot with its own schema name removed from every definition, so `a.t` in one
    /// schema and `b.t` in the other read the same. Scripts are written for the target's schema
    /// through `search_path`, not by name.
    pub fn without_own_schema(mut self) -> Self {
        let schema = self.schema.clone();
        let strip = |text: &mut String| *text = strip_schema(text, &schema);
        for table in &mut self.tables {
            table
                .constraints
                .iter_mut()
                .for_each(|c| strip(&mut c.definition));
            table
                .indexes
                .iter_mut()
                .for_each(|i| strip(&mut i.definition));
            table.columns.iter_mut().for_each(|c| {
                c.default.iter_mut().for_each(&strip);
                c.generated.iter_mut().for_each(&strip);
                strip(&mut c.type_name);
            });
        }
        self.triggers
            .iter_mut()
            .for_each(|t| strip(&mut t.definition));
        self.views.iter_mut().for_each(|v| strip(&mut v.body));
        self.routines
            .iter_mut()
            .for_each(|r| strip(&mut r.definition));
        self
    }
}

/// Removes `schema.` / `"schema".` where it qualifies a name; text that merely ends the same way
/// (`other_schema.x`) stays.
///
/// ```
/// use mamutesql_core::schema_snapshot::strip_schema;
/// assert_eq!(strip_schema("ON public.t USING btree", "public"), "ON t USING btree");
/// ```
pub fn strip_schema(text: &str, schema: &str) -> String {
    let quoted = format!("\"{}\".", schema.replace('"', "\"\""));
    let plain = format!("{schema}.");
    let without_quoted = remove_prefix_marker(text, &quoted);
    remove_prefix_marker(&without_quoted, &plain)
}

fn remove_prefix_marker(text: &str, marker: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(found) = rest.find(marker) {
        let (before, after) = rest.split_at(found);
        result.push_str(before);
        let glued = result.chars().last().is_some_and(is_identifier_char);
        if glued {
            result.push_str(marker);
        }
        rest = &after[marker.len()..];
    }
    result.push_str(rest);
    result
}

fn is_identifier_char(character: char) -> bool {
    character.is_alphanumeric()
        || character == '_'
        || character == '$'
        || character == '"'
        || character == '.'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_and_quoted_qualifiers_go() {
        assert_eq!(strip_schema("ON public.t", "public"), "ON t");
        assert_eq!(strip_schema("ON \"My S\".t", "My S"), "ON t");
    }

    #[test]
    fn names_that_only_end_like_the_schema_stay() {
        assert_eq!(
            strip_schema("x other_public.t", "public"),
            "x other_public.t"
        );
        assert_eq!(strip_schema("\"a\".public.t", "public"), "\"a\".public.t");
    }

    #[test]
    fn text_without_the_schema_is_untouched() {
        assert_eq!(strip_schema("CHECK (a > 0)", "public"), "CHECK (a > 0)");
    }
}
