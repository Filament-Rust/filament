//! Assertions used by panel tests.
use filament_schemas::Node;

pub fn assert_has_field(nodes: &[Node], key: &str) {
    assert!(find(nodes, key), "expected a field named {key}");
}

fn find(nodes: &[Node], key: &str) -> bool {
    nodes.iter().any(|node| match node {
        Node::Field { key: field, .. } | Node::Text { key: field, .. } => field == key,
        Node::Section { children, .. } | Node::Grid { children, .. } => find(children, key),
        Node::Tabs { tabs } => tabs.iter().any(|tab| find(&tab.children, key)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use filament_schemas::Node;

    #[test]
    fn a_nested_field_is_found() {
        let nodes = vec![Node::Section {
            label: "Main".into(),
            children: vec![Node::Field {
                key: "title".into(),
                component: "text-input".into(),
                props: serde_json::json!({}),
            }],
        }];
        assert_has_field(&nodes, "title");
    }
}
