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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TableTab {
    pub name: String,
    pub label: String,
    pub active: bool,
}

impl TableTab {
    pub fn make(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            active: false,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilterKind {
    Number,
    Ternary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableFilter {
    pub name: String,
    pub label: String,
    pub kind: FilterKind,
    pub active: bool,
    pub value: Option<String>,
}

impl TableFilter {
    pub fn number(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::bare(name, label, FilterKind::Number)
    }

    pub fn ternary(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::bare(name, label, FilterKind::Ternary)
    }

    fn bare(name: impl Into<String>, label: impl Into<String>, kind: FilterKind) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            kind,
            active: false,
            value: None,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self.active = true;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TableAction {
    pub name: String,
    pub label: String,
    pub method: String,
    pub url: String,
    pub requires_confirmation: bool,
}

impl TableAction {
    pub fn make(
        name: impl Into<String>,
        label: impl Into<String>,
        method: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            method: method.into(),
            url: url.into(),
            requires_confirmation: false,
        }
    }

    pub fn requires_confirmation(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageWindow {
    pub last_page: u64,
    pub from: Option<u64>,
    pub to: Option<u64>,
}

pub fn page_window(total: u64, page: u64, per_page: u64, count: u64) -> PageWindow {
    let last_page = if per_page == 0 {
        1
    } else {
        total.div_ceil(per_page).max(1)
    };
    if count == 0 {
        return PageWindow {
            last_page,
            from: None,
            to: None,
        };
    }
    let from = page.saturating_sub(1) * per_page + 1;
    PageWindow {
        last_page,
        from: Some(from),
        to: Some(from + count - 1),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportColumn {
    pub name: String,
}

fn csv_cell(value: &str) -> String {
    let guarded = if value.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{value}")
    } else {
        value.to_owned()
    };
    if guarded.contains(['"', ',', '\n', '\r']) {
        format!("\"{}\"", guarded.replace('"', "\"\""))
    } else {
        guarded
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    Empty,
    UnbalancedQuote,
}

/// Reads the CSV that [`export_csv`] writes.
///
/// A leading `'` is removed when the next character is one that [`export_csv`] prefixes, so a
/// spreadsheet-safe `=1+1` comes back as `=1+1`.
pub fn parse_csv(input: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let text = input.strip_prefix('\u{feff}').unwrap_or(input);
    if text.trim().is_empty() {
        return Err(CsvError::Empty);
    }
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            } else {
                field.push(ch);
            }
        } else if ch == '"' && field.is_empty() {
            quoted = true;
        } else if ch == ',' {
            row.push(csv_value(std::mem::take(&mut field)));
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(csv_value(std::mem::take(&mut field)));
            if !(row.len() == 1 && row[0].is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            field.push(ch);
        }
    }
    if quoted {
        return Err(CsvError::UnbalancedQuote);
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(csv_value(field));
        rows.push(row);
    }
    Ok(rows)
}

fn csv_value(value: String) -> String {
    let Some(rest) = value.strip_prefix('\'') else {
        return value;
    };
    if rest.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        rest.to_owned()
    } else {
        value
    }
}

pub fn export_csv(columns: &[ExportColumn], rows: &[Vec<String>]) -> String {
    let mut lines = vec![
        columns
            .iter()
            .map(|column| csv_cell(&column.name))
            .collect::<Vec<_>>()
            .join(","),
    ];
    for row in rows {
        lines.push(
            row.iter()
                .map(|cell| csv_cell(cell))
                .collect::<Vec<_>>()
                .join(","),
        );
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
        let tab = TableTab::make("mine", "Mine").active(true);
        assert!(tab.active);
        assert_eq!(tab.name, "mine");
        let votes = TableFilter::number("votesMin", "Minimum votes").value("3");
        assert_eq!(votes.kind, FilterKind::Number);
        assert!(votes.active);
        assert_eq!(votes.value.as_deref(), Some("3"));
        let comments = TableFilter::ternary("hasComments", "Has comments");
        assert_eq!(comments.kind, FilterKind::Ternary);
        assert!(!comments.active);
        assert_eq!(comments.value, None);
        let action = TableAction::make("delete", "Delete", "POST", "/admin/notes/bulk")
            .requires_confirmation();
        assert!(action.requires_confirmation);
        let window = page_window(16, 2, 15, 1);
        assert_eq!(window.last_page, 2);
        assert_eq!(window.from, Some(16));
        assert_eq!(window.to, Some(16));
        assert_eq!(page_window(0, 1, 15, 0).from, None);
        let csv = export_csv(
            &[ExportColumn {
                name: "title".into(),
            }],
            &[vec!["Hello".into()]],
        );
        assert_eq!(csv, "title\nHello");
        let quoted = export_csv(
            &[ExportColumn {
                name: "title".into(),
            }],
            &[
                vec!["Hello, Rust".into()],
                vec!["say \"hi\"".into()],
                vec!["=1+1".into()],
            ],
        );
        assert_eq!(quoted, "title\n\"Hello, Rust\"\n\"say \"\"hi\"\"\"\n'=1+1");
        assert_eq!(
            parse_csv(&quoted).unwrap(),
            vec![
                vec!["title".to_string()],
                vec!["Hello, Rust".to_string()],
                vec!["say \"hi\"".to_string()],
                vec!["=1+1".to_string()],
            ]
        );
        assert_eq!(parse_csv("").unwrap_err(), CsvError::Empty);
        assert_eq!(parse_csv("\"open").unwrap_err(), CsvError::UnbalancedQuote);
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
