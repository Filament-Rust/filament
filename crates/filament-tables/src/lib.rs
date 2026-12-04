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
    Select,
    Query,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterOption {
    pub value: String,
    pub label: String,
}

impl FilterOption {
    pub fn make(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableFilter {
    pub name: String,
    pub label: String,
    pub kind: FilterKind,
    pub active: bool,
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<FilterOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedSort {
    pub column: String,
    pub direction: String,
}

impl AppliedSort {
    pub fn new(column: impl Into<String>, descending: bool) -> Self {
        Self {
            column: column.into(),
            direction: if descending { "desc".into() } else { "asc".into() },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableSummary {
    pub column: String,
    pub label: String,
    pub aggregate: String,
    pub value: Option<String>,
}

impl TableSummary {
    pub fn sum(column: impl Into<String>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self::make(column, label, "sum", Some(value.into()))
    }

    pub fn count(column: impl Into<String>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self::make(column, label, "count", Some(value.into()))
    }

    pub fn minimum(column: impl Into<String>, label: impl Into<String>, value: Option<String>) -> Self {
        Self::make(column, label, "min", value)
    }

    pub fn maximum(column: impl Into<String>, label: impl Into<String>, value: Option<String>) -> Self {
        Self::make(column, label, "max", value)
    }

    fn make(
        column: impl Into<String>,
        label: impl Into<String>,
        aggregate: impl Into<String>,
        value: Option<String>,
    ) -> Self {
        Self {
            column: column.into(),
            label: label.into(),
            aggregate: aggregate.into(),
            value,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableGrouping {
    pub column: String,
    pub label: String,
}

impl TableGrouping {
    pub fn make(column: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            column: column.into(),
            label: label.into(),
        }
    }
}

pub fn visible_columns<'a>(requested: Option<&str>, allowed: &'a [&'a str]) -> Result<Vec<&'a str>, ()> {
    let Some(requested) = requested.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(allowed.to_vec());
    };
    let mut chosen = Vec::new();
    for name in requested.split(',') {
        let name = name.trim();
        let Some(column) = allowed.iter().copied().find(|column| *column == name) else {
            return Err(());
        };
        if chosen.contains(&column) {
            return Err(());
        }
        chosen.push(column);
    }
    Ok(chosen)
}

pub fn selected_ids(requested: Option<&str>) -> Result<Option<Vec<u64>>, ()> {
    let Some(requested) = requested.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let mut ids = Vec::new();
    for token in requested.split(',') {
        let token = token.trim();
        if token.is_empty() {
            return Err(());
        }
        let id = token.parse::<u64>().map_err(|_| ())?;
        if ids.contains(&id) {
            return Err(());
        }
        ids.push(id);
    }
    Ok(Some(ids))
}

pub fn sort_descending(direction: Option<&str>) -> Result<bool, ()> {
    match direction.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(false),
        Some("asc") => Ok(false),
        Some("desc") => Ok(true),
        Some(_) => Err(()),
    }
}

impl TableFilter {
    pub fn number(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::bare(name, label, FilterKind::Number)
    }

    pub fn ternary(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::bare(name, label, FilterKind::Ternary)
    }

    pub fn select(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::bare(name, label, FilterKind::Select)
    }

    pub fn query(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::bare(name, label, FilterKind::Query)
    }

    pub fn options(mut self, options: Vec<FilterOption>) -> Self {
        self.options = options;
        self
    }

    fn bare(name: impl Into<String>, label: impl Into<String>, kind: FilterKind) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            kind,
            active: false,
            value: None,
            options: Vec::new(),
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageLink {
    pub page: u64,
    pub url: String,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableLinks {
    pub previous: Option<String>,
    pub next: Option<String>,
    pub pages: Vec<PageLink>,
}

/// Page numbers a list should show.
///
/// Seven pages or fewer are all shown. A longer list keeps page 1, the last page, and the two
/// pages on either side of `current`. A `current` past the end is treated as the last page for
/// the window, so the caller can mark none of those pages active.
pub fn page_numbers(last_page: u64, current: u64) -> Vec<u64> {
    let last = last_page.max(1);
    let current = current.clamp(1, last);
    if last <= 7 {
        return (1..=last).collect();
    }
    let start = current.saturating_sub(2).max(1);
    let end = current.saturating_add(2).min(last);
    let mut pages = std::collections::BTreeSet::from([1, last]);
    for page in start..=end {
        pages.insert(page);
    }
    pages.into_iter().collect()
}

pub fn page_links(last_page: u64, current: u64, mut url: impl FnMut(u64) -> String) -> Vec<PageLink> {
    page_numbers(last_page, current)
        .into_iter()
        .map(|page| PageLink {
            active: page == current,
            url: url(page),
            page,
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableEmpty {
    pub heading: String,
    pub description: String,
}

impl TableEmpty {
    pub fn when_empty(total: u64, heading: impl Into<String>, description: impl Into<String>) -> Option<Self> {
        (total == 0).then(|| Self {
            heading: heading.into(),
            description: description.into(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Breadcrumb {
    pub label: String,
    pub url: Option<String>,
}

impl Breadcrumb {
    pub fn link(label: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            url: Some(url.into()),
        }
    }

    pub fn current(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            url: None,
        }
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

/// Splits `column:operator:value` rules joined by `|`.
///
/// A blank query is no rules. The value keeps any extra `:`. An empty rule, column, operator, or
/// value is an error. The caller decides which columns and operators exist.
pub fn parse_rules(input: Option<&str>) -> Result<Vec<QueryRule>, ()> {
    let Some(input) = input.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(Vec::new());
    };
    let mut rules = Vec::new();
    for part in input.split('|') {
        let mut pieces = part.splitn(3, ':');
        let column = pieces.next().unwrap_or("").trim();
        let operator = pieces.next().unwrap_or("").trim();
        let Some(value) = pieces.next() else {
            return Err(());
        };
        let value = value.trim();
        if column.is_empty() || operator.is_empty() || value.is_empty() {
            return Err(());
        }
        rules.push(QueryRule {
            column: column.to_owned(),
            operator: operator.to_owned(),
            value: value.to_owned(),
        });
    }
    Ok(rules)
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
        let owner = TableFilter::select("owner", "Owner").options(vec![FilterOption::make("none", "No owner")]);
        assert_eq!(owner.kind, FilterKind::Select);
        assert_eq!(owner.options[0].label, "No owner");
        assert!(!owner.active);
        assert_eq!(comments.kind, FilterKind::Ternary);
        assert_eq!(AppliedSort::new("title", false).direction, "asc");
        assert_eq!(AppliedSort::new("votes", true).direction, "desc");
        assert_eq!(sort_descending(None), Ok(false));
        assert_eq!(sort_descending(Some("  ")), Ok(false));
        assert_eq!(sort_descending(Some("asc")), Ok(false));
        assert_eq!(sort_descending(Some("desc")), Ok(true));
        assert_eq!(sort_descending(Some("DESC")), Err(()));
        assert_eq!(selected_ids(None), Ok(None));
        assert_eq!(selected_ids(Some("  ")), Ok(None));
        assert_eq!(selected_ids(Some("2, 1")), Ok(Some(vec![2, 1])));
        assert_eq!(selected_ids(Some("1,1")), Err(()));
        assert_eq!(selected_ids(Some("1,")), Err(()));
        assert_eq!(selected_ids(Some("nope")), Err(()));
        let allowed = ["title", "votes", "owner"];
        assert_eq!(visible_columns(None, &allowed).unwrap(), allowed);
        assert_eq!(visible_columns(Some("  "), &allowed).unwrap(), allowed);
        assert_eq!(visible_columns(Some("owner, title"), &allowed).unwrap(), ["owner", "title"]);
        assert!(visible_columns(Some("secret"), &allowed).is_err());
        assert!(visible_columns(Some("title,title"), &allowed).is_err());
        assert!(visible_columns(Some("title,"), &allowed).is_err());
        assert_eq!(TableGrouping::make("owner", "Owner").column, "owner");
        let summary = TableSummary::sum("votes", "Votes", "3");
        assert_eq!(summary.aggregate, "sum");
        assert_eq!(summary.value.as_deref(), Some("3"));
        assert_eq!(TableSummary::count("title", "Notes", "2").aggregate, "count");
        assert_eq!(TableSummary::minimum("votes", "Minimum", None).value, None);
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

    #[test]
    fn page_numbers_keep_the_ends_of_a_long_list() {
        assert_eq!(page_numbers(1, 1), vec![1]);
        assert_eq!(page_numbers(2, 1), vec![1, 2]);
        assert_eq!(page_numbers(20, 1), vec![1, 2, 3, 20]);
        assert_eq!(page_numbers(20, 10), vec![1, 8, 9, 10, 11, 12, 20]);
        assert_eq!(page_numbers(20, 20), vec![1, 18, 19, 20]);
        assert_eq!(page_numbers(20, 30), vec![1, 18, 19, 20]);
        assert_eq!(parse_rules(None).unwrap(), Vec::new());
        assert!(parse_rules(Some("  ")).unwrap().is_empty());
        let rules = parse_rules(Some(" title : contains : a:b | votes : gt : 3 ")).unwrap();
        assert_eq!(rules[0].column, "title");
        assert_eq!(rules[0].operator, "contains");
        assert_eq!(rules[0].value, "a:b");
        assert_eq!(rules[1].operator, "gt");
        assert!(parse_rules(Some("title:contains:")).is_err());
        assert!(parse_rules(Some("title:contains:a|")).is_err());
        assert_eq!(TableFilter::query("rules", "Query").kind, FilterKind::Query);
        let links = page_links(2, 2, |page| format!("/admin/notes?page={page}"));
        assert_eq!(links[0].page, 1);
        assert!(!links[0].active);
        assert!(links[1].active);
        assert_eq!(links[1].url, "/admin/notes?page=2");
    }
}
