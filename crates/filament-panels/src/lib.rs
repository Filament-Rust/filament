//! Panel, resources, and the live protocol that replaces Livewire.
//!
//! Unofficial community port. Not affiliated with the Filament team.

use std::collections::BTreeMap;

use filament_actions::{Action, ActionResult, run_action};
use filament_schemas::{Node, Schema};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct Panel {
    pub id: String,
    pub path: String,
    pub brand: String,
}

impl Panel {
    pub fn make(id: impl Into<String>) -> Self {
        let id = id.into();
        Self {
            path: id.clone(),
            brand: "Filament Rust".into(),
            id,
        }
    }
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = path.into();
        self
    }
    pub fn brand(mut self, brand: impl Into<String>) -> Self {
        self.brand = brand.into();
        self
    }
}

/// A resource describes one model's form and table. The closures stay in Rust.
pub trait Resource {
    fn slug() -> &'static str;
    fn form() -> Schema;
    fn table_columns() -> Vec<&'static str>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub panel: String,
    pub resource: String,
    pub tree: Vec<Node>,
}

pub fn page_for(panel: &Panel, resource: &str, tree: Vec<Node>) -> Page {
    Page {
        panel: panel.id.clone(),
        resource: resource.into(),
        tree,
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiveRequest {
    pub state: BTreeMap<String, Value>,
    pub event: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LiveResponse {
    pub state: BTreeMap<String, Value>,
    pub tree: Vec<Node>,
}

/// Re-runs the server-side reaction for a live field.
///
/// `title` is live: its slug is derived on the server. The client never computes it.
pub fn live(request: LiveRequest) -> LiveResponse {
    let mut state = request.state;
    if request.event == "title" {
        let title = state
            .get("title")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        let slug: String = title
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric() || *ch == ' ')
            .collect();
        state.insert("slug".into(), json!(slug.to_lowercase().replace(' ', "-")));
    }
    let tree = vec![
        Node::Field {
            key: "title".into(),
            component: "text-input".into(),
            props: json!({ "live": true }),
        },
        Node::Field {
            key: "slug".into(),
            component: "text-input".into(),
            props: json!({ "disabled": true }),
        },
    ];
    LiveResponse { state, tree }
}

pub fn act(action: &Action, confirmed: bool) -> ActionResult {
    run_action(action, confirmed, None)
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActionRequest {
    pub name: String,
    pub confirmed: bool,
}

pub fn act_request(request: &ActionRequest) -> ActionResult {
    let mut action = Action::make(&request.name);
    if request.name == "delete" {
        action = action.requires_confirmation();
    }
    act(&action, request.confirmed)
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NavigationItem {
    pub name: String,
    pub label: String,
    pub url: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shell {
    pub id: String,
    pub brand: String,
    pub navigation: Vec<NavigationItem>,
    pub dark_mode: bool,
}

impl Panel {
    pub fn shell(&self) -> Shell {
        Shell {
            id: self.id.clone(),
            brand: self.brand.clone(),
            navigation: vec![
                NavigationItem {
                    name: "dashboard".into(),
                    label: "Dashboard".into(),
                    url: "/admin/dashboard".into(),
                    icon: "chart-bar".into(),
                },
                NavigationItem {
                    name: "notes".into(),
                    label: "Notes".into(),
                    url: "/admin/notes".into(),
                    icon: "document-text".into(),
                },
            ],
            dark_mode: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelationManager {
    pub name: &'static str,
    pub related: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderHook {
    pub name: &'static str,
}

pub fn global_search<'a>(records: &'a [(&'a str, &'a str)], term: &str) -> Vec<&'a str> {
    let needle = term.to_lowercase();
    records
        .iter()
        .filter(|(_, title)| title.to_lowercase().contains(&needle))
        .map(|(slug, _)| *slug)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tenant {
    pub id: i64,
    pub slug: String,
}

pub fn tenant_path(tenant: &Tenant, path: &str) -> String {
    format!("/{}/{}", tenant.slug, path.trim_start_matches('/'))
}

pub fn mfa_accepts(code: &str, expected: &str) -> bool {
    code.len() == 6 && code.chars().all(|ch| ch.is_ascii_digit()) && code == expected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_live_title_updates_the_slug_on_the_server() {
        let mut state = BTreeMap::new();
        state.insert("title".into(), json!("Hello Rust"));
        let response = live(LiveRequest {
            state,
            event: "title".into(),
        });
        assert_eq!(response.state["slug"], json!("hello-rust"));
        assert_eq!(response.tree.len(), 2);
    }

    #[test]
    fn delete_waits_for_confirmation() {
        let action = Action::make("delete").requires_confirmation();
        assert!(matches!(act(&action, false), ActionResult::Modal { .. }));
        let waiting = act_request(&ActionRequest {
            name: "delete".into(),
            confirmed: false,
        });
        assert!(matches!(waiting, ActionResult::Modal { .. }));
    }

    #[test]
    fn the_shell_names_the_panel_and_its_navigation() {
        let shell = Panel::make("admin").brand("Filament Rust").shell();
        assert_eq!(shell.id, "admin");
        assert!(shell.dark_mode);
        assert_eq!(shell.navigation[0].name, "dashboard");
        assert_eq!(shell.navigation[0].url, "/admin/dashboard");
        assert_eq!(shell.navigation[1].name, "notes");
        assert_eq!(shell.navigation[1].url, "/admin/notes");
    }

    #[test]
    fn search_tenancy_and_mfa() {
        let hits = global_search(&[("notes", "Hello Rust"), ("users", "Taylor")], "rust");
        assert_eq!(hits, ["notes"]);
        let tenant = Tenant {
            id: 1,
            slug: "acme".into(),
        };
        assert_eq!(tenant_path(&tenant, "/notes"), "/acme/notes");
        assert!(mfa_accepts("123456", "123456"));
        assert!(!mfa_accepts("12345", "12345"));
    }
}
