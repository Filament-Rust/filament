//! Shared types for the admin panel.
//!
//! This crate is an unofficial community port. It is not affiliated with the Filament team.

use serde::{Deserialize, Serialize};

/// A model the panel can read and write by column name.
///
/// `#[derive(FilamentModel)]` from `filament-macros` generates this. Sort, search and filter
/// go through [`allow_column`], which rejects any name that is not a real column.
pub trait FilamentModel {
    fn columns() -> &'static [&'static str];
    fn get_column(&self, name: &str) -> Option<String>;
    fn set_column(&mut self, name: &str, value: &str) -> Result<(), ColumnError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColumnError {
    Unknown(String),
    Invalid { column: String, message: String },
}

impl std::fmt::Display for ColumnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "unknown column `{name}`"),
            Self::Invalid { column, message } => {
                write!(f, "invalid value for `{column}`: {message}")
            }
        }
    }
}

impl std::error::Error for ColumnError {}

/// Returns the column when it belongs to `allowed`. Used before any SQL is built.
pub fn allow_column<'a>(name: &'a str, allowed: &[&str]) -> Result<&'a str, ColumnError> {
    if allowed.contains(&name) {
        Ok(name)
    } else {
        Err(ColumnError::Unknown(name.to_owned()))
    }
}

/// `ORDER BY` fragment. The caller binds nothing: the column was checked against the model.
pub fn order_sql(column: &str, descending: bool, allowed: &[&str]) -> Result<String, ColumnError> {
    let column = allow_column(column, allowed)?;
    let direction = if descending { "desc" } else { "asc" };
    Ok(format!("{column} {direction}"))
}

/// A `column LIKE` predicate and its bound value. The value is never interpolated.
pub fn search_binding(
    column: &str,
    term: &str,
    allowed: &[&str],
) -> Result<(String, String), ColumnError> {
    let column = allow_column(column, allowed)?;
    Ok((format!("{column} like ?"), format!("%{term}%")))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Color {
    Gray,
    Primary,
    Success,
    Warning,
    Danger,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Heroicon {
    DocumentText,
    User,
    Cog,
    Home,
    Tag,
    Shield,
}

pub trait HasLabel {
    fn label(&self) -> &'static str;
}

pub trait HasColor {
    fn color(&self) -> Color;
}

pub trait HasIcon {
    fn icon(&self) -> Heroicon;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_columns_are_rejected() {
        let allowed = ["title", "votes"];
        assert!(allow_column("title", &allowed).is_ok());
        assert!(matches!(
            allow_column("password", &allowed),
            Err(ColumnError::Unknown(_))
        ));
        assert!(order_sql("votes", true, &allowed).unwrap().contains("desc"));
        let (sql, bound) = search_binding("title", "rust", &allowed).unwrap();
        assert_eq!(sql, "title like ?");
        assert_eq!(bound, "%rust%");
        assert!(search_binding("email", "x", &allowed).is_err());
    }
}
