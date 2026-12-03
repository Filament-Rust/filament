//! Table columns, filters and the query description sent to the client.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextColumn {
    pub name: String,
    pub searchable: bool,
    pub sortable: bool,
}
impl TextColumn {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            searchable: false,
            sortable: false,
        }
    }
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Ternary {
    Yes,
    No,
    Blank,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableSchema {
    pub columns: Vec<TextColumn>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableQuery {
    pub search: String,
    pub sort: Option<String>,
    pub descending: bool,
    pub page: u32,
}

impl TableQuery {
    pub fn first_page() -> Self {
        Self {
            search: String::new(),
            sort: None,
            descending: false,
            page: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportColumn {
    pub name: String,
}

pub fn export_csv(columns: &[ExportColumn], rows: &[Vec<String>]) -> String {
    let mut lines = vec![
        columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>()
            .join(","),
    ];
    for row in rows {
        lines.push(row.join(","));
    }
    lines.join("\n")
}

pub fn group_rows<'a>(
    rows: &'a [(&'a str, &'a str)],
) -> std::collections::BTreeMap<&'a str, Vec<&'a str>> {
    let mut groups = std::collections::BTreeMap::new();
    for (group, title) in rows {
        groups.entry(*group).or_insert_with(Vec::new).push(*title);
    }
    groups
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryRule {
    pub column: String,
    pub operator: String,
    pub value: String,
}

pub fn rule_sql(
    rule: &QueryRule,
    allowed: &[&str],
) -> Result<String, filament_support::ColumnError> {
    let column = filament_support::allow_column(&rule.column, allowed)?;
    match rule.operator.as_str() {
        "=" | ">" | "<" => Ok(format!("{column} {} ?", rule.operator)),
        _ => Err(filament_support::ColumnError::Unknown(
            rule.operator.clone(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_column_can_be_searched_and_sorted() {
        let column = TextColumn::make("title").searchable().sortable();
        assert!(column.searchable && column.sortable);
        let csv = export_csv(
            &[ExportColumn {
                name: "title".into(),
            }],
            &[vec!["Hello".into()]],
        );
        assert_eq!(csv, "title\nHello");
        let groups = group_rows(&[("open", "A"), ("open", "B"), ("done", "C")]);
        assert_eq!(groups["open"], ["A", "B"]);
        let rule = QueryRule {
            column: "title".into(),
            operator: "=".into(),
            value: "Hello".into(),
        };
        assert_eq!(rule_sql(&rule, &["title"]).unwrap(), "title = ?");
        assert!(
            rule_sql(
                &QueryRule {
                    column: "secret".into(),
                    operator: "=".into(),
                    value: "x".into()
                },
                &["title"]
            )
            .is_err()
        );
    }
}
