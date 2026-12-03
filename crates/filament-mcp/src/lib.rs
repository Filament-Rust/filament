//! Tools an AI agent can call against a Filament Rust app and its docs.
//!
//! Unofficial community port. Not affiliated with the Filament team.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tool {
    pub name: &'static str,
    pub summary: &'static str,
}

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "list_resources",
        summary: "List the panels and resources registered in the app.",
    },
    Tool {
        name: "describe_resource",
        summary: "Return the form and table schema of one resource.",
    },
    Tool {
        name: "search_docs",
        summary: "Search the Markdown docs shipped with the package.",
    },
    Tool {
        name: "scaffold_resource",
        summary: "Print a Resource skeleton for a model.",
    },
];

pub fn find_tool(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

pub fn ai_install() -> &'static str {
    "Add filament-admin to the app, register FilamentServiceProvider, and read /llms.txt before editing a resource."
}

pub fn scaffold_resource(name: &str) -> String {
    format!(
        "pub struct {name}Resource;\n\nimpl Resource for {name}Resource {{\n    fn slug() -> &'static str {{ \"{slug}\" }}\n    fn form() -> Schema {{ Schema::new() }}\n    fn table_columns() -> Vec<&'static str> {{ vec![] }}\n}}\n",
        slug = name.to_lowercase(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_documented_tools_exist() {
        assert!(find_tool("search_docs").is_some());
        assert!(scaffold_resource("Post").contains("PostResource"));
        assert!(ai_install().contains("filament-admin"));
    }
}
